use super::timeline::clock;
use super::*;
use crate::{
    advisor::Kind,
    builds,
    combat::{self, Combat},
    live::Prompt,
    plans::{PLANS, label},
};

fn menu(n: &Night) -> Option<&Prompt> {
    n.live.as_ref()?.prompt.as_ref()
}

fn purchase(a: &Night, b: &Night) -> Option<String> {
    if a.number != b.number || a.depth != b.depth || a.depth.is_none() {
        return None;
    }
    let x = &menu(a)?.decision;
    let y = &menu(b)?.decision;
    if x.kind != Kind::Shop
        || y.kind != Kind::Shop
        || x.options.len() != y.options.len() + 1
        || x.prices.len() != x.options.len()
        || y.prices.len() != y.options.len()
    {
        return None;
    }
    let cost = x.gold?.checked_sub(y.gold?)?;
    if cost == 0 {
        return None;
    }
    let mut left: Vec<_> = x.options.iter().zip(&x.prices).collect();
    for (o, price) in y.options.iter().zip(&y.prices) {
        let i = left.iter().position(|(old, p)| {
            old.id == o.id
                && *p == price
                && old.details.get("Object") == o.details.get("Object")
                && old.metric("Well") == o.metric("Well")
        })?;
        left.swap_remove(i);
    }
    let (item, price) = left.first()?;
    (!item.blocked && **price == cost).then(|| format!("{} · {cost}g", label(&item.id)))
}

fn change(a: Option<f64>, b: Option<f64>) -> Option<f64> {
    let delta = b? - a?;
    (delta >= 0.).then_some(delta)
}
fn room(rows: &[Night]) -> Vec<String> {
    let mut lines = vec![];
    let mut counters = rows.iter().filter_map(|r| r.combat.as_ref());
    if let Some(first) = counters.next()
        && let Some(last) = counters.next_back()
    {
        let mut stats = vec![];
        for (name, delta) in [
            ("dealt", change(Some(first.total()), Some(last.total()))),
            ("taken", change(first.damage(), last.damage())),
            ("gate HP", change(first.payments(), last.payments())),
            ("healed", change(healed(first), healed(last))),
        ] {
            if let Some(n) = delta.filter(|n| *n > 0.) {
                stats.push(format!("{n:.0} {name}"))
            }
        }
        if !stats.is_empty() {
            lines.push(stats.join("  ·  "))
        }
    }
    let mut shop = None;
    let mut previous = None::<&Night>;
    for n in rows {
        if let Some(p) = menu(n)
            && p.decision.kind == Kind::Shop
        {
            if let Some(item) = shop.and_then(|before| purchase(before, n)) {
                lines.push(format!("Likely purchase · {item}"))
            }
            shop = Some(n)
        }
        if let Some(prev) = previous
            && let Some([l, _]) = prev.defiance
            && let Some([r, _]) = n.defiance
            && r < l
        {
            let mut s = format!("{} Death Defiance used", l - r);
            if let Some((a, b)) = prev
                .combat
                .as_ref()
                .and_then(|c| c.attackers.as_ref())
                .zip(n.combat.as_ref().and_then(|c| c.attackers.as_ref()))
            {
                let mut sources = b.iter().filter(|(k, v)| {
                    k.as_str() != "TrialUpgrade" && **v > a.get(*k).copied().unwrap_or_default()
                });
                if let Some((source, _)) = sources.next()
                    && sources.next().is_none()
                {
                    s.push_str(&format!(
                        " · damage in this interval from {}",
                        label(source)
                    ));
                }
            }
            lines.push(s);
        }
        if n.defiance.is_some() {
            previous = Some(n)
        }
    }
    lines
}
fn healed(c: &Combat) -> Option<f64> {
    c.session.as_ref()?.get("Healed").copied()
}

fn since_pick(rows: &[Night]) -> Option<String> {
    let (i, last) = rows
        .iter()
        .enumerate()
        .rev()
        .find_map(|(i, r)| Some((i, r.live.as_ref()?)))?;
    if last.last_pick.is_empty() {
        return None;
    }
    let (start, a) = rows[..=i]
        .iter()
        .enumerate()
        .rev()
        .filter_map(|(j, n)| Some((j, n.live.as_ref()?)))
        .find(|(_, l)| l.picks < last.picks)?;
    if a.picks.checked_add(1) != Some(last.picks) {
        return None;
    }
    let mut frames = rows[start + 1..=i].iter().filter_map(|r| r.combat.as_ref());
    let base = frames.next()?;
    let end = frames.next_back()?;
    if base
        .dealt
        .iter()
        .any(|(k, n)| end.dealt.get(k).is_none_or(|v| v < n))
    {
        return None;
    }
    let diff = end
        .dealt
        .iter()
        .map(|(k, n)| {
            (
                k.clone(),
                n - base.dealt.get(k).copied().unwrap_or_default(),
            )
        })
        .collect();
    let top = combat::breakdown(&diff)
        .into_iter()
        .filter(|(_, n)| *n > 0.)
        .take(3)
        .map(|(k, v)| format!("{k} {v:.0}"))
        .collect::<Vec<_>>();
    (!top.is_empty()).then(|| {
        format!(
            "Damage since {}  ·  {}",
            label(&last.last_pick),
            top.join("  ·  ")
        )
    })
}

fn reconsider(rows: &[Night], custom: Option<&builds::Build>) -> Option<Prompt> {
    let n = rows.last()?;
    let mut menu = menu(n)?.clone();
    menu.decision.selected().ok()?;
    let mut window = combat::Window::default();
    let mut recent = None;
    for frame in rows {
        if let (Some(d), Some(t), Some(c)) = (frame.depth, frame.seconds, frame.combat.as_ref()) {
            recent = window.recent(frame.number, d, t, c)
        }
    }
    menu.evaluate(custom, n.defiance, n.combat.as_ref(), recent.as_ref());
    Some(menu)
}

fn graph(ui: &mut Ui, rows: &[Night]) -> Option<usize> {
    ui.horizontal_wrapped(|ui| {
        ui.colored_label(MINT, "Health");
        ui.colored_label(GOLD, "Usable Magick");
        ui.colored_label(MUTED, "·  % of capacity over recorded time");
    });
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 80.), Sense::click());
    let p = ui.painter();
    p.rect_filled(rect, 4., PANEL);
    let first = rows.iter().find_map(|r| r.seconds).unwrap_or_default();
    let span = rows
        .iter()
        .filter_map(|r| r.seconds)
        .max()
        .unwrap_or(first)
        .saturating_sub(first)
        .max(1);
    let mut prev = [None, None];
    for n in rows {
        let Some(t) = n.seconds else {
            prev = [None, None];
            continue;
        };
        let x = rect.left() + rect.width() * t.saturating_sub(first) as f32 / span as f32;
        let mag = n
            .combat
            .as_ref()
            .and_then(|c| Some([c.mana?, c.available_mana.or(c.max_mana)?]));
        for (i, pair) in [n.health, mag].into_iter().enumerate() {
            let Some([v, max]) = pair.filter(|v| v[1] > 0) else {
                prev[i] = None;
                continue;
            };
            let pt = pos2(
                x,
                rect.bottom() - rect.height() * v.min(max) as f32 / max as f32,
            );
            if let Some(from) = prev[i] {
                p.line_segment([from, pt], Stroke::new(1.7_f32, [MINT, GOLD][i]));
            }
            if prev[i].is_none() {
                p.circle_filled(pt, 2., [MINT, GOLD][i]);
            }
            prev[i] = Some(pt)
        }
    }
    let pointer = response
        .hover_pos()
        .or_else(|| response.interact_pointer_pos())?;
    let (i, x) = rows
        .iter()
        .enumerate()
        .filter_map(|(i, n)| {
            Some((
                i,
                rect.left() + rect.width() * n.seconds?.saturating_sub(first) as f32 / span as f32,
            ))
        })
        .min_by(|a, b| (a.1 - pointer.x).abs().total_cmp(&(b.1 - pointer.x).abs()))?;
    p.vline(x, rect.y_range(), Stroke::new(1_f32, IVORY));
    let n = &rows[i];
    let mut info = clock(n.seconds);
    if let Some([hp, max]) = n.health {
        info += &format!("  ·  {hp}/{max} HP");
    }
    if let Some(m) = n.combat.as_ref().and_then(|c| c.mana) {
        info += &format!("  ·  {m} Magick");
    }
    let clicked = response.clicked();
    response.on_hover_text(info);
    clicked.then_some(i)
}

impl Connections {
    pub fn analysis(&mut self, ui: &mut Ui, custom: Option<&builds::Build>, screen: &mut usize) {
        let Some(rows) = self.frames.get(..=self.index()) else {
            return;
        };
        let Some(n) = rows.last() else { return };
        let mut jump = graph(ui, rows);
        if let Some(p) = PLANS.iter().find(|p| p.aspect == n.aspect) {
            builds::run(p, custom, |p| {
                let goals = p
                    .goals
                    .iter()
                    .filter(|g| crate::advisor::satisfied(&n.traits, g.1))
                    .count();
                ui.label(format!(
                    "{}  ·  {goals}/{} boon goals equipped",
                    p.name,
                    p.goals.len()
                ));
            });
        }
        if let Some(original) = menu(n) {
            let choice = |m: &Prompt| {
                m.best
                    .as_ref()
                    .map(|a| a.title.as_str())
                    .unwrap_or(if m.hint.is_some() {
                        "Reroll"
                    } else {
                        "No clear pick"
                    })
                    .to_owned()
            };
            ui.colored_label(
                GOLD,
                format!("Recorded · {} · {}", original.build, choice(original)),
            );
            if let Some(now) = reconsider(rows, custom) {
                ui.colored_label(
                    MINT,
                    format!("Recalculated · {} · {}", now.build, choice(&now)),
                );
                if let Some(a) = now.best {
                    ui.label(a.reason);
                } else if let Some(h) = now.hint {
                    ui.label(h);
                }
            }
        }
        if let Some(s) = since_pick(rows) {
            ui.label(s);
            ui.small("Observed totals since the pick. Other effects can contribute.");
        }
        ui.separator();
        ui.label(
            RichText::new("Room breakdown")
                .font(heading(21.))
                .color(GOLD),
        );
        ui.small("Through the selected event · partial rooms include only observed changes.");
        let mut end = rows.len();
        while end > 0 {
            let last = &rows[end - 1];
            let start = rows[..end]
                .iter()
                .rposition(|r| r.depth != last.depth || r.number != last.number)
                .map_or(0, |v| v + 1);
            let section = &rows[start..end];
            let id = section.iter().rev().find_map(|r| {
                r.live
                    .as_ref()
                    .map(|l| &l.room)
                    .filter(|s| !s.is_empty())
                    .or_else(|| (!r.room_id.is_empty()).then_some(&r.room_id))
            });
            let reward = section
                .iter()
                .rev()
                .find_map(|r| r.reward.as_deref())
                .unwrap_or("");
            let title = format!(
                "{}  ·  Room {}   {}   {}",
                clock(last.seconds),
                last.depth.map_or("—".into(), |d| d.to_string()),
                id.map_or_else(String::new, |v| label(v)),
                reward
            );
            if ui
                .link(RichText::new(title).color(MINT))
                .on_hover_text("Jump to room start")
                .clicked()
            {
                jump = Some(start);
            }
            for line in room(section) {
                ui.label(line);
            }
            end = start;
        }
        if jump.is_some() {
            self.seek(jump, screen);
        }
    }
}

#[test]
fn shopping_needs_an_exact_inventory_and_gold_delta() {
    let shop = |s: &str| Night {
        depth: Some(2),
        live: Some(crate::live::State {
            prompt: Some(
                crate::bridge::parse(&format!("1|2|shop|60/90|TorchDetonateAspect|{s}"))
                    .unwrap()
                    .0,
            ),
            ..Default::default()
        }),
        ..Default::default()
    };
    let before = shop("gold,800|ZeusUpgrade,,,0,150|ZeusUpgrade,,,0,450");
    let after = shop("gold,350|ZeusUpgrade,,,0,150");
    assert!(purchase(&before, &after).unwrap().ends_with("450g"));
    assert!(purchase(&before, &shop("gold,650|ZeusUpgrade,,,0,150")).is_none());
    assert!(purchase(&before, &shop("gold,350|HeraUpgrade,,,0,150")).is_none());
    let original = menu(&before).unwrap().clone();
    assert!(reconsider(std::slice::from_ref(&before), None).is_some());
    assert_eq!(menu(&before), Some(&original));
}

#[test]
fn private_archive_analysis() -> anyhow::Result<()> {
    let Some(path) = std::env::var_os("HADES2_TEST_RECORDING") else {
        return Ok(());
    };
    let rows = recordings::read(&fs::File::open(path)?)?;
    let mut offers = 0;
    for (i, n) in rows.iter().enumerate() {
        if menu(n).is_some()
            && let Some(p) = reconsider(&rows[..=i], None)
        {
            offers += 1;
            if let Some(a) = p.best {
                assert!(!p.decision.options[a.index].blocked)
            }
        }
    }
    let receipts = rows
        .chunk_by(|x, y| x.depth == y.depth)
        .flat_map(room)
        .filter(|s| s.starts_with("Likely purchase"))
        .collect::<Vec<_>>();
    eprintln!(
        "{} samples · {offers} replayed menus · {receipts:?}",
        rows.len()
    );
    let mut view = Connections {
        active: Some("night-replay.archive".into()),
        frames: rows,
        ..Default::default()
    };
    let mut picks = std::collections::BTreeSet::new();
    for i in 0..view.frames.len() {
        view.cursor = Some(i);
        if view.pick_badge().is_some() {
            picks.insert(view.frames[i].live.as_ref().unwrap().picks);
        }
    }
    eprintln!("{} distinct matched menu positions", picks.len());
    view.cursor = None;
    let ctx = Context::default();
    crate::ui::art::setup(&ctx);
    let _ = ctx.run(RawInput::default(), |ctx| {
        CentralPanel::default().show(ctx, |ui| view.analysis(ui, None, &mut 0));
    });
    Ok(())
}
