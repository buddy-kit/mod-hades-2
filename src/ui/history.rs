mod offers;
use super::{App, Night, art::*};
use crate::{
    advisor::{Decision, apply},
    plans::{self, PLANS, label},
    replay::kind,
};
use egui::*;
pub(super) fn paper(ui: &Ui) -> Frame {
    Frame::new()
        .fill(PANEL)
        .stroke(Stroke::new(1_f32, LINE))
        .corner_radius(3.)
        .inner_margin(Margin::symmetric(
            14,
            if ui.ctx().content_rect().height() < 840. {
                8
            } else {
                14
            },
        ))
}

pub(super) fn run_heading(ui: &mut Ui, n: &Night) {
    let compact = ui.available_width() < 550.;
    let (r, _) =
        ui.allocate_exact_size(Vec2::splat(if compact { 36. } else { 46. }), Sense::hover());
    icon(ui, &n.aspect, r, GOLD);
    let width = (ui.available_width() - 52.).clamp(110., 420.);
    ui.allocate_ui_with_layout(
        vec2(width, if compact { 40. } else { 50. }),
        Layout::top_down(Align::Min),
        |ui| {
            ui.spacing_mut().item_spacing.y = 0.;
            let name = format!("{}  ·  Night {}", plans::aspect(&n.aspect), n.number);
            ui.add(
                Label::new(
                    RichText::new(&name)
                        .font(heading(if compact { 21. } else { 27. }))
                        .color(GOLD),
                )
                .truncate(),
            )
            .on_hover_text(name);
            let sub = format!("{}   /   {}", plans::weapon(&n.weapon), n.route);
            ui.add(Label::new(RichText::new(&sub).size(15.).color(MINT)).truncate())
                .on_hover_text(sub);
        },
    );
}

fn loadout_item(id: &str) -> bool {
    if id.starts_with("Dummy") {
        return false;
    }
    if let Some(t) = crate::icons::CATALOG.get().and_then(|c| c.get(id)) {
        return !matches!(t.source, "Reward" | "Aspect");
    }
    ["Boon", "Keepsake", "Trait", "Blessing", "Curse", "Talent"]
        .iter()
        .any(|suffix| id.ends_with(suffix))
}

#[test]
fn filter_loadout_includes_chaos_without_display_helpers() {
    for id in [
        "ChaosHiddenRoomRewardCurse",
        "ChaosDoorHealBlessing",
        "RoomRewardMaxManaTrait",
    ] {
        assert!(loadout_item(id));
    }
    for id in ["DummyBloodDisplayBoon", "VanillaState", "AirEssence"] {
        assert!(!loadout_item(id));
    }
}

impl App {
    pub(super) fn history(&mut self, ui: &mut Ui, short: bool) {
        if ui.ctx().content_rect().width() < 700. && ui.button("‹ Runs").clicked() {
            self.connections.drawer = true;
        }
        let recording = self.connections.recording_selected();
        let from = self
            .connections
            .source(ui, &mut self.screen, self.profile.current.as_ref());
        if from.is_none() && self.connections.recording_selected() {
            return;
        }
        let Some(n) = from.or_else(|| self.nights().nth(self.night).cloned()) else {
            ui.label(
                RichText::new(super::RUN_HISTORY)
                    .font(heading(27.))
                    .color(GOLD),
            );
            ui.label(&self.status);
            ui.label("Your first saved night will appear here. You can try the build planner now.");
            return;
        };
        if !recording {
            ui.horizontal(|ui| run_heading(ui, &n));
        }
        let mut area = ui.available_rect_before_wrap();
        let sidebar = recording && !short && area.width() >= 675.;
        if sidebar {
            let width = (area.width() - 634.).clamp(293., 448.);
            let right = Rect::from_min_max(area.right_top() - vec2(width, 0.), area.right_bottom());
            area.max.x = right.left() - 10.;
            ui.scope_builder(UiBuilder::new().max_rect(right), |ui| {
                self.connections.events(ui, &mut self.screen)
            });
        }
        let analysis = recording && self.connections.analyze;
        let review = if analysis { None } else { self.review(&n) };
        let docked = !short && review.as_ref().is_some_and(|r| r.dock(ui, &mut area));
        let mut show = |ui: &mut Ui| {
            if recording && !sidebar {
                ui.collapsing("Events", |ui| {
                    ui.set_max_height(206.);
                    self.connections.events(ui, &mut self.screen);
                });
            }
            if !docked && let Some(panel) = &review {
                panel.show(ui);
            }
            paper(ui).show(ui, |ui| {
                ui.set_width(ui.available_width());
                if analysis {
                    self.connections
                        .analysis(ui, self.editor.book.selected(), &mut self.screen);
                } else {
                    self.details(ui, &n);
                }
            });
        };
        if short {
            show(ui)
        } else {
            ui.scope_builder(UiBuilder::new().max_rect(area), |ui| {
                ScrollArea::vertical()
                    .id_salt("build-state")
                    .auto_shrink([false, false])
                    .show(ui, show);
            });
        }
    }
    fn details(&mut self, ui: &mut Ui, n: &Night) {
        let t = super::connections::clock(n.seconds);
        ui.horizontal_wrapped(|ui| {
            if let Some([hp, max]) = n.health {
                ui.label(
                    RichText::new(format!("Health  {hp}/{max}")).color(if hp <= max / 3 {
                        GOLD
                    } else {
                        IVORY
                    }),
                );
            }
            if let Some([left, max]) = n.defiance {
                ui.label(
                    RichText::new(format!("Death Defiance  {left}/{max}")).color(if left == 0 {
                        GOLD
                    } else {
                        MINT
                    }),
                );
            }
            if let Some(count) = n.spent_here.filter(|n| *n > 0) {
                ui.label(RichText::new(format!("{count} used this room")).color(GOLD));
            }
            if let Some(c) = &n.combat {
                if let Some((m, cap)) = c.mana.zip(c.available_mana.or(c.max_mana)) {
                    ui.colored_label(LILAC, format!("Magick  {m}/{cap}"));
                }
                if let Some(a) = c.armor.filter(|a| *a > 0) {
                    ui.label(format!("{a} Armor"));
                }
            }
            if let Some(live) = &n.live {
                if let Some(g) = live.gold {
                    ui.colored_label(GOLD, format!("{g} gold"));
                }
                if let Some(r) = live.rolls {
                    ui.label(format!("Rerolls  {r}"));
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            let mut context = vec![];
            if !matches!(n.outcome.as_str(), "Checkpoint" | "Observed" | "") {
                context.push(n.outcome.clone());
            }
            if n.seconds.is_some() {
                context.push(t);
            }
            if let Some(d) = n.depth {
                context.push(format!("Room {d}"));
            }
            if let Some(f) = n.fear {
                context.push(format!("Fear {f}"));
            }
            let picks = n
                .live
                .as_ref()
                .map_or(n.screens.len(), |l| l.picks as usize);
            if picks > 0 {
                context.push(if picks == 1 {
                    "1 choice".into()
                } else {
                    format!("{picks} choices")
                });
            }
            if !context.is_empty() {
                ui.colored_label(MUTED, context.join("  ·  "));
            }
            if let Some(i) = PLANS.iter().position(|p| p.aspect == n.aspect)
                && ui.button("Plan from night").clicked()
            {
                self.editor.filter = Default::default();
                if self
                    .editor
                    .book
                    .selected()
                    .is_some_and(|b| b.aspect == n.aspect)
                {
                    self.select(i)
                } else {
                    self.choose(i)
                }
                self.held = n.traits.clone();
                self.tab = super::Tab::Builds;
                self.scroll = true;
            }
        });
        line(ui);
        if let Some(live) = &n.live
            && !live.last_pick.is_empty()
        {
            ui.label(format!("Last pick  ·  {}", label(&live.last_pick)));
        }
        if let Some(g) = &n.reward {
            ui.label(format!("Room reward  ·  {g}"));
        }
        if n.next_pool.is_some() || !n.exits.is_empty() {
            ui.collapsing("Checkpoint details", |ui| {
                if let Some(pool) = &n.next_pool {
                    ui.label(format!("Next reward pool  ·  {pool}"));
                }
                if !n.exits.is_empty() {
                    ui.label(format!("Saved exits (partial)  ·  {}", n.exits.join(", ")));
                }
            });
        }
        if !n.screens.is_empty() {
            self.choices(ui, n);
            line(ui);
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Loadout").font(heading(19.)).color(GOLD));
            let mut count = 0;
            for k in n.traits.iter().filter(|k| loadout_item(k)) {
                count += 1;
                let (r, response) = ui.allocate_exact_size(Vec2::splat(35.), Sense::hover());
                icon(ui, k, r, LINE);
                response.on_hover_text(label(k));
            }
            if count == 0 {
                ui.colored_label(MUTED, "No items recorded");
            }
        });
        if let Some(c) = &n.combat {
            line(ui);
            combat(ui, c, self.connections.room_damage());
        }
    }
}

fn combat(ui: &mut Ui, c: &crate::combat::Combat, room: Option<(f64, Option<f64>)>) {
    let total = c.total();
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("Damage").font(heading(21.)).color(GOLD));
        ui.label(
            RichText::new(format!("{total:.0} dealt"))
                .font(bold(17.))
                .color(MINT),
        );
        if let Some(n) = c.damage() {
            ui.label(RichText::new(format!("{n:.0} taken")).color(LILAC));
        }
        if let Some(cost) = c.payments().filter(|n| *n > 0.) {
            ui.label(format!("{cost:.0} HP paid"));
        }
        if let Some(raw) = c.taken.filter(|v| Some(*v) != c.damage()) {
            ui.label(format!("{raw:.0} raw"))
                .on_hover_text("Game total including payments and overkill");
        }
        if let Some((max, cap)) = c.max_mana.zip(c.available_mana)
            && max > cap
        {
            ui.label(format!("{} Magick primed", max - cap));
        }
    });
    if let Some((outgoing, incoming)) = room {
        let taken = incoming
            .map(|n| format!("  ·  {n:.0} taken"))
            .unwrap_or_default();
        ui.label(
            RichText::new(format!(
                "Since first room sample   ·   {outgoing:.0} dealt{taken}"
            ))
            .color(MUTED),
        );
    }
    for (name, n) in crate::combat::breakdown(&c.dealt) {
        let portion = (n / total) as f32;
        let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 19.), Sense::hover());
        let painter = ui.painter_at(row);
        let color = match name {
            "Attack" | "Ω Attack" | "Special" | "Ω Special" | "Cast" | "Dash-Strike" => MINT,
            "Moros blasts" => GOLD,
            _ => LILAC,
        };
        let mut track = row;
        track.min.x += 136.;
        track.max.x -= 115.;
        if track.width() > 15. {
            track = track.shrink2(vec2(0., 6.));
            painter.rect_filled(track, 3., PANEL);
            track.max.x = track.min.x + track.width() * portion;
            painter.rect_filled(track, 3., color);
        }
        painter.text(
            row.left_center(),
            Align2::LEFT_CENTER,
            name,
            bold(14.),
            color,
        );
        painter.text(
            row.right_center(),
            Align2::RIGHT_CENTER,
            format!("{n:.0}   ·   {:.1}%", portion * 100.),
            FontId::proportional(14.),
            IVORY,
        );
    }
    if let Some(from) = &c.attackers {
        let mut sources: Vec<_> = from
            .iter()
            .filter(|(k, n)| **n > 0. && k.as_str() != "TrialUpgrade")
            .collect();
        sources.sort_by(|a, b| b.1.total_cmp(a.1));
        if !sources.is_empty() {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Taken from").color(LILAC));
                for (id, n) in sources {
                    let source = match id.as_str() {
                        "HephaestusUpgradeRoomWeapon" => "Hephaestus trial".into(),
                        _ => label(id).replace('_', " "),
                    };
                    ui.label(format!("{source}  {n:.0}"));
                }
            });
        }
    }
    if let Some(s) = &c.session
        && !s.is_empty()
    {
        ui.horizontal_wrapped(|ui| {
            for (key, n) in s {
                if let Some((kind @ ("Uses" | "Rooms"), id)) = key.split_once('_') {
                    ui.label(format!(
                        "{} · {n:.0} {} left",
                        crate::plans::label(id),
                        kind.to_lowercase()
                    ));
                }
            }
            ui.label(RichText::new("This session").color(GOLD));
            for (key, name) in [
                ("Hits", "hits"),
                ("Healed", "HP healed"),
                ("Overkill", "overkill"),
                ("ArmorDamage", "armor damage"),
                ("EnemyHP", "enemy HP"),
                ("BlastHits", "blast hits"),
                ("Crits", "crits"),
                ("Doubles", "double hits"),
                ("Spent", "Magick spent"),
                ("Gained", "regained"),
            ] {
                if let Some(v) = s.get(key) {
                    ui.label(format!("{v:.0} {name}"));
                }
            }
        });
    }
}

#[test]
fn damage_view_handles_handheld_width_and_zero_totals() {
    for width in [320., 720., 1280.] {
        let ctx = Context::default();
        setup(&ctx);
        let c=crate::combat::Combat::parse("c2,ProjectileTorchGhost/15005/MassiveSlamBlast/1000,,,WeaponTorch/60,280,80,40,5,Hits/60/Crits/10").unwrap();
        let frame = ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 640.))),
                ..Default::default()
            },
            |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    combat(ui, &c, Some((640., Some(28.))));
                    combat(ui, &Default::default(), None);
                    assert!(ui.min_rect().width() <= width);
                });
            },
        );
        assert!(!frame.shapes.is_empty());
    }
}
