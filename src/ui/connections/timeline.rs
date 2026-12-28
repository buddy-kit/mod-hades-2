use super::*;
use crate::{model::Screen, plans::label};
use std::collections::BTreeSet;

#[derive(Default)]
pub(super) struct Transport {
    next: Option<Instant>,
    fast: bool,
    pub(super) jump: bool,
    marks: BTreeSet<usize>,
    error: bool,
}

fn clock(seconds: Option<u32>) -> String {
    seconds.map_or("—".into(), |s| format!("{}:{:02}", s / 60, s % 60))
}

fn event(n: &Night, prev: Option<&Night>) -> (String, Color32) {
    let before = prev.and_then(|v| v.live.as_ref());
    let now = n.live.as_ref();
    if !matches!(n.outcome.as_str(), "Checkpoint" | "Observed" | "") {
        return (n.outcome.clone(), GOLD);
    }
    if let Some(old) = prev {
        let spent = n
            .spent_total
            .zip(old.spent_total)
            .map(|(a, b)| a.saturating_sub(b))
            .or_else(|| {
                n.defiance
                    .zip(old.defiance)
                    .map(|(a, b)| b[0].saturating_sub(a[0]))
            });
        if let Some(k) = spent.filter(|v| *v > 0) {
            return (format!("Death Defiance  ×{k}"), GOLD);
        }
        if let Some(l) = now
            && !l.last_pick.is_empty()
            && l.picks > before.map_or(old.screens.len() as u32, |v| v.picks)
        {
            return (label(&l.last_pick), MINT);
        }
        if n.screens.len() > old.screens.len()
            && let Some(pick) = n.screens.last().and_then(Screen::pick)
        {
            return (label(&pick.id), MINT);
        }
    }
    if let Some(p) = now.and_then(|s| s.prompt.as_ref()) {
        if before
            .and_then(|s| s.rolls)
            .zip(now.and_then(|s| s.rolls))
            .is_some_and(|(a, b)| a > b)
        {
            return (format!("Reroll · {}", p.title()), LILAC);
        }
        return (p.title().into(), LILAC);
    }
    if let Some(depth) = n.depth
        && prev.is_none_or(|o| o.depth != n.depth)
    {
        return (format!("Room {depth}"), IVORY);
    }
    if let Some((a, b)) = before.and_then(|s| s.gold).zip(now.and_then(|s| s.gold))
        && a != b
    {
        return (format!("{:+} gold", i64::from(b) - i64::from(a)), GOLD);
    }
    if let Some((a, b)) = prev.and_then(|o| o.health).zip(n.health)
        && a != b
    {
        return (format!("Health  {}/{}", b[0], b[1]), IVORY);
    }
    if let Some((old, current)) = prev.and_then(|p| p.combat.as_ref()).zip(n.combat.as_ref()) {
        let delta = current.total() - old.total();
        if delta > 0.0 {
            return (format!("{delta:.0} damage dealt"), MINT);
        }
    }
    if let Some(reward) = &n.reward {
        return (reward.clone(), MUTED);
    }
    (
        if n.live.is_some() {
            "Room update"
        } else {
            "Checkpoint"
        }
        .into(),
        MUTED,
    )
}

// Keep decisions made during a paused game clock reachable.
fn positions(rows: &[Night]) -> Vec<f32> {
    let mut time = 0;
    let mut offsets = vec![];
    let mut x = 0.;
    for (i, n) in rows.iter().enumerate() {
        let next = n.seconds.unwrap_or(time).max(time);
        if i > 0 {
            x += (next - time).max(1) as f32;
        }
        offsets.push(x);
        time = next;
    }
    for v in &mut offsets {
        *v /= x.max(1.);
    }
    offsets
}

impl Connections {
    pub(crate) fn prior_menu(&self, index: usize, screen: &Screen) -> Option<&crate::live::Prompt> {
        if self.save_history || self.active.is_none() {
            return None;
        }
        let depth = screen.room?;
        let menu = self
            .frames
            .get(..=self.index())?
            .iter()
            .rev()
            .find_map(|frame| {
                let live = frame.live.as_ref()?;
                let p = live.prompt.as_ref()?;
                (frame.depth == Some(depth)
                    && live.picks as usize == index
                    && p.decision.kind == crate::replay::kind(&screen.giver))
                .then_some(p)
            })?;
        let rows = &menu.decision.options;
        (rows.len() == screen.options.len()
            && rows.iter().zip(&screen.options).all(|(a, b)| {
                a.id == b.id
                    && a.rarity == b.rarity
                    && a.replaces == b.replaces
                    && a.blocked == b.blocked
            }))
        .then_some(menu)
    }
    pub(crate) fn room_damage(&self) -> Option<(f64, Option<f64>)> {
        if self.active.is_none() || self.save_history {
            return None;
        }
        let i = self.index();
        let n = self.frames.get(i)?;
        let end = n.combat.as_ref()?;
        let start = self.frames[..=i]
            .iter()
            .rev()
            .take_while(|r| r.depth == n.depth && r.number == n.number)
            .filter_map(|r| r.combat.as_ref())
            .last()?;
        let dealt = end.total() - start.total();
        let taken = end
            .taken
            .zip(start.taken)
            .map(|(e, s)| e - s)
            .filter(|n| *n >= 0.);
        (dealt > 0. || taken.is_some_and(|n| n > 0.)).then_some((dealt.max(0.), taken))
    }
    fn index(&self) -> usize {
        let end = self.frames.len().saturating_sub(1);
        self.cursor.unwrap_or(end).min(end)
    }
    fn seek(&mut self, where_to: Option<usize>, screen: &mut usize) {
        self.cursor = where_to;
        if where_to.is_some() {
            self.pinned = true;
        }
        self.transport.jump = true;
        self.transport.next = None;
        if let Some(n) = self.frames.get(self.index()) {
            *screen = n.screens.len().saturating_sub(1);
        }
    }
    pub fn step_event(&mut self, by: isize, screen: &mut usize) {
        if self.frames.is_empty() {
            return;
        }
        let at = self
            .index()
            .saturating_add_signed(by)
            .min(self.frames.len() - 1);
        self.seek(Some(at), screen);
    }
    pub fn follow(&mut self, screen: &mut usize) {
        self.seek(None, screen);
    }
    fn bookmarks(&self) -> Option<PathBuf> {
        let id = self.active.as_ref()?.file_stem()?;
        Some(
            paths::data()
                .ok()?
                .join("bookmarks")
                .join(id)
                .with_extension("json"),
        )
    }
    pub(super) fn restore_marks(&mut self) {
        self.transport = Transport {
            jump: true,
            ..Default::default()
        };
        if let Some(path) = self.bookmarks()
            && path.metadata().is_ok_and(|m| m.len() <= 4096)
            && let Ok(raw) = fs::read(path)
        {
            self.transport.marks = serde_json::from_slice(&raw).unwrap_or_default();
        }
    }
    pub fn mark(&mut self) {
        if self.frames.is_empty() {
            return;
        }
        let Some(path) = self.bookmarks() else { return };
        let i = self.index();
        let mut marks = self.transport.marks.clone();
        if !marks.insert(i) {
            marks.remove(&i);
        }
        let save = || -> anyhow::Result<()> {
            let dir = path.parent().unwrap();
            fs::create_dir_all(dir)?;
            let tmp = tempfile::NamedTempFile::new_in(dir)?;
            serde_json::to_writer(&tmp, &marks)?;
            tmp.persist(&path)?;
            Ok(())
        };
        self.transport.error = save().is_err();
        if !self.transport.error {
            self.transport.marks = marks;
        }
    }
    pub fn events(&mut self, ui: &mut Ui, screen: &mut usize) {
        let at = self.index();
        let jump = std::mem::take(&mut self.transport.jump);
        let mut next = None;
        ScrollArea::vertical()
            .id_salt("events")
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.;
                for (i, n) in self.frames.iter().enumerate() {
                    let (r, response) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 32.), Sense::click());
                    if jump && i == at {
                        response.scroll_to_me(Some(Align::Center));
                    }
                    if response.clicked() {
                        next = Some(i);
                    }
                    if !ui.is_rect_visible(r) {
                        continue;
                    }
                    let (name, color) = event(n, i.checked_sub(1).map(|j| &self.frames[j]));
                    let p = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
                    if i == at || response.hovered() {
                        p.rect_filled(r, 4., if i == at { JADE } else { PANEL });
                    }
                    p.circle_filled(
                        r.left_center() + vec2(8., 0.),
                        if self.transport.marks.contains(&i) {
                            5.
                        } else {
                            2.5
                        },
                        if self.transport.marks.contains(&i) {
                            GOLD
                        } else {
                            color
                        },
                    );
                    p.text(
                        r.left_center() + vec2(18., 0.),
                        Align2::LEFT_CENTER,
                        clock(n.seconds),
                        bold(14.),
                        MUTED,
                    );
                    p.text(
                        r.left_center() + vec2(68., 0.),
                        Align2::LEFT_CENTER,
                        &name,
                        bold(15.),
                        color,
                    );
                    response.on_hover_text(name);
                }
            });
        if next.is_some() {
            self.seek(next, screen);
        }
    }

    fn play(&mut self, screen: &mut usize) {
        if self.transport.next.take().is_none() {
            let i = if self.index() + 1 == self.frames.len() {
                0
            } else {
                self.index()
            };
            self.seek(Some(i), screen);
            self.schedule();
        }
    }
    fn schedule(&mut self) {
        let i = self.index();
        if let Some(after) = self.frames.get(i + 1) {
            let dt = after
                .seconds
                .zip(self.frames[i].seconds)
                .map_or(1, |(b, a)| b.saturating_sub(a))
                .clamp(1, 5);
            self.transport.next = Some(
                Instant::now()
                    + Duration::from_millis(
                        u64::from(dt) * if self.transport.fast { 250 } else { 1000 },
                    ),
            );
        }
    }
    pub(super) fn timeline(&mut self, ui: &mut Ui, screen: &mut usize) -> usize {
        let end = self.frames.len() - 1;
        if !ui.ctx().wants_keyboard_input() && !Popup::is_any_open(ui.ctx()) {
            let pressed = |key| ui.input(|s| s.key_pressed(key));
            if pressed(Key::ArrowLeft) {
                self.step_event(-1, screen);
            }
            if pressed(Key::ArrowRight) {
                self.step_event(1, screen);
            }
            if pressed(Key::Home) {
                self.seek(Some(0), screen);
            }
            if pressed(Key::End) {
                self.follow(screen);
            }
            if pressed(Key::Space) {
                self.play(screen);
            }
            if pressed(Key::M) {
                self.mark();
            }
        }
        if let Some(next) = self.transport.next
            && next <= Instant::now()
        {
            self.step_event(1, screen);
            self.schedule();
        }
        let at = self.index();
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(clock(self.frames[at].seconds))
                    .font(bold(20.))
                    .color(GOLD),
            );
            ui.label(format!(
                "/ {}    ·    Event {} of {}",
                clock(self.frames[end].seconds),
                at + 1,
                end + 1
            ));
            if ui
                .button(if self.transport.marks.contains(&at) {
                    "Unmark"
                } else {
                    "Mark"
                })
                .on_hover_text("Bookmark this event · M")
                .clicked()
            {
                self.mark();
            }
            if self.transport.error {
                ui.colored_label(GOLD, "Bookmark could not be saved");
            }
        });
        let (r, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), 30.), Sense::click_and_drag());
        let positions = positions(&self.frames);
        let track = r.shrink2(vec2(7., 0.));
        let point = |i: usize| track.left_center() + vec2(track.width() * positions[i], 0.);
        let p = ui.painter();
        p.line_segment(
            [track.left_center(), track.right_center()],
            Stroke::new(3_f32, LINE),
        );
        p.line_segment([point(0), point(at)], Stroke::new(3_f32, MINT));
        for (i, n) in self.frames.iter().enumerate() {
            let mark = self.transport.marks.contains(&i);
            let (_, color) = event(n, i.checked_sub(1).map(|j| &self.frames[j]));
            p.circle_filled(point(i), 3., color);
            if mark {
                p.circle_filled(point(i) - vec2(0., 10.), 3., GOLD);
            }
        }
        p.circle_filled(point(at), 7., INK);
        p.circle_stroke(point(at), 6., Stroke::new(2_f32, MINT));
        if let Some(pos) = response
            .interact_pointer_pos()
            .or_else(|| response.hover_pos())
        {
            let i = (0..=end)
                .min_by(|&a, &b| {
                    (point(a).x - pos.x)
                        .abs()
                        .total_cmp(&(point(b).x - pos.x).abs())
                })
                .unwrap();
            if response.clicked() || response.dragged() {
                self.seek(Some(i), screen);
            }
            let n = &self.frames[i];
            response.on_hover_text(format!(
                "{}   {}",
                clock(n.seconds),
                event(n, i.checked_sub(1).map(|j| &self.frames[j])).0
            ));
        }
        ui.horizontal_wrapped(|ui| {
            if ui.add_enabled(at > 0, Button::new("‹ Earlier")).clicked() {
                self.step_event(-1, screen);
            }
            if ui
                .add_enabled(
                    end > 0,
                    Button::new(if self.transport.next.is_some() {
                        "Pause"
                    } else {
                        "Play"
                    }),
                )
                .on_hover_text("Replay events · waits capped at five seconds")
                .clicked()
            {
                self.play(screen);
            }
            if ui
                .button(if self.transport.fast { "4×" } else { "1×" })
                .clicked()
            {
                self.transport.fast = !self.transport.fast;
            }
            if ui.add_enabled(at < end, Button::new("Later ›")).clicked() {
                self.step_event(1, screen);
            }
            if ui
                .selectable_label(self.cursor.is_none(), "Follow latest")
                .clicked()
            {
                self.follow(screen);
            }
        });
        if self.transport.next.is_some() {
            ui.ctx().request_repaint_after(Duration::from_millis(100));
        }
        if ui.ctx().content_rect().width() < 920. {
            ui.collapsing("Events", |ui| {
                ui.set_max_height(162.);
                self.events(ui, screen);
            });
        }
        self.index()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::State;

    fn frames() -> Vec<Night> {
        let mut f = Night {
            number: 278,
            depth: Some(6),
            seconds: Some(106),
            outcome: "Checkpoint".into(),
            defiance: Some([3, 3]),
            ..Default::default()
        };
        let mut rows = vec![f.clone()];
        f.defiance = Some([1, 3]);
        f.live = Some(State {
            room: "F_MiniBoss01".into(),
            ..Default::default()
        });
        rows.push(f.clone());
        f.seconds = Some(114);
        rows.push(f);
        rows
    }

    #[test]
    fn paused_clock_and_older_files() {
        let rows = frames();
        let times = positions(&rows);
        assert!(times[0] < times[1] && times[1] < times[2]);
        assert_eq!(event(&rows[1], Some(&rows[0])).0, "Death Defiance  ×2");
        assert_eq!(positions(&[Night::default()]), [0.]);
        assert!(positions(&[]).is_empty());
    }
    #[test]
    fn live_rollover_keeps_paused_event_and_follow_resumes() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let root = recordings::library(dir.path()).originals;
        fs::create_dir_all(&root)?;
        let live = root.join("night-sample12.jsonl");
        fs::write(&live, [])?;
        let mut c = Connections::default();
        c.scan_library(dir.path());
        c.frames = frames();
        let mut screen = 0;
        c.step_event(-1, &mut screen);
        assert_eq!(c.index(), 1);
        fs::rename(&live, live.with_extension("archive"))?;
        c.scan_library(dir.path());
        assert_eq!(c.index(), 1);
        c.follow(&mut screen);
        assert_eq!(c.index(), 2);
        c.play(&mut screen);
        assert_eq!(c.index(), 0);
        assert!(c.transport.next.is_some());
        c.step_event(50, &mut screen);
        assert_eq!(c.index(), 2);
        assert!(c.transport.next.is_none());
        Ok(())
    }
    #[test]
    fn timeline_and_list_accept_narrow_and_wide_sizes() {
        let mut c = Connections {
            frames: frames(),
            ..Default::default()
        };
        for (w, h) in [(480., 320.), (720., 412.), (1280., 800.)] {
            let ctx = Context::default();
            setup(&ctx);
            let frame = ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(w, h))),
                    ..Default::default()
                },
                |ctx| {
                    CentralPanel::default().show(ctx, |ui| {
                        let mut screen = 0;
                        assert_eq!(c.timeline(ui, &mut screen), 2);
                        c.events(ui, &mut screen);
                        assert!(ui.min_rect().width() <= w);
                    });
                },
            );
            assert!(!frame.shapes.is_empty());
        }
    }
}

#[test]
fn recorded_menu_requires_prior_matching_rows() {
    let (p, _) = crate::bridge::parse(
        "1|8|boon|24/80|TorchDetonateAspect|ZeusWeaponBoon,Rare,,0|ZeusManaBoon,Common,,0",
    )
    .unwrap();
    let mut screen = Screen {
        giver: "ZeusUpgrade".into(),
        room: Some(2),
        options: p.decision.options.clone(),
    };
    screen.options[0].chosen = Some(true);
    let menu = Night {
        depth: Some(2),
        live: Some(crate::live::State {
            prompt: Some(p.clone()),
            ..Default::default()
        }),
        ..Default::default()
    };
    let mut c = Connections {
        active: Some("night-sample12.archive".into()),
        frames: vec![Night::default(), menu],
        cursor: Some(0),
        ..Default::default()
    };
    assert!(c.prior_menu(0, &screen).is_none());
    c.cursor = None;
    assert_eq!(c.prior_menu(0, &screen), Some(&p));
    assert!(c.prior_menu(1, &screen).is_none());
    screen.options.reverse();
    assert!(c.prior_menu(0, &screen).is_none());
}
