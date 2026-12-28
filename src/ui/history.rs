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
    ui.allocate_ui_with_layout(vec2(width, 0.), Layout::top_down(Align::Min), |ui| {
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
    });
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
            ui.label(RichText::new("Chronicle").font(heading(27.)).color(GOLD));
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
        let mut show = |ui: &mut Ui| {
            if recording && !sidebar {
                ui.collapsing("Events", |ui| {
                    ui.set_max_height(206.);
                    self.connections.events(ui, &mut self.screen);
                });
            }
            self.details(ui, &n);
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
        let t = n
            .seconds
            .map(|s| format!("{}:{:02}", s / 60, s % 60))
            .unwrap_or_else(|| "—".into());
        if n.health.is_some() || n.defiance.is_some() {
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
                        RichText::new(format!("Death Defiance  {left}/{max}"))
                            .color(if left == 0 { GOLD } else { MINT }),
                    );
                }
                if let Some(count) = n.spent_here.filter(|n| *n > 0) {
                    ui.label(RichText::new(format!("{count} used this room")).color(GOLD));
                }
            });
        }
        if let Some(g) = &n.reward {
            ui.label(format!("Room reward  ·  {g}"));
        }
        if let Some(pool) = &n.next_pool {
            ui.label(format!("Next reward pool  ·  {pool}"));
        }
        if !n.exits.is_empty() {
            ui.label(format!("Saved exits (partial)  ·  {}", n.exits.join(", ")));
        }
        ui.horizontal_wrapped(|ui| {
            for detail in [
                n.outcome.to_owned(),
                format!("Time  {t}"),
                format!("Depth  {}", n.depth.map_or("—".into(), |d| d.to_string())),
                format!("Fear  {}", n.fear.map_or("—".into(), |v| v.to_string())),
                match n
                    .live
                    .as_ref()
                    .map_or(n.screens.len(), |l| l.picks as usize)
                {
                    1 => "1 choice".into(),
                    count => format!("{count} choices"),
                },
            ] {
                ui.add(
                    Button::new(detail)
                        .fill(PANEL)
                        .wrap_mode(TextWrapMode::Extend)
                        .sense(Sense::hover()),
                );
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
        if let Some(live) = &n.live {
            ui.horizontal_wrapped(|ui| {
                if let Some(g) = live.gold {
                    ui.label(format!("{g} gold"));
                }
                if let Some(r) = live.rolls {
                    ui.label(format!("Rerolls  {r}"));
                }
                if !live.last_pick.is_empty() {
                    ui.label(format!("Last pick  ·  {}", label(&live.last_pick)));
                }
            });
            if let Some(p) = &live.prompt {
                ui.label(RichText::new(p.title()).font(heading(21.)).color(GOLD));
                if !p.build.is_empty() {
                    ui.label(format!("Recorded advice  ·  {}", p.build));
                }
                for (i, o) in p.decision.options.iter().enumerate() {
                    let top = p.best.as_ref().is_some_and(|a| a.index == i);
                    let color = if top { MINT } else { IVORY };
                    ui.horizontal_wrapped(|ui| {
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(35.), Sense::hover());
                        icon(ui, &o.id, r, color);
                        ui.label(RichText::new(label(&o.id)).font(bold(17.)).color(color));
                        ui.label(RichText::new(p.detail(i)).color(MUTED));
                    });
                }
                if let Some(text) = p.best.as_ref().map(|v| &v.reason).or(p.hint.as_ref()) {
                    ui.label(RichText::new(text).color(MINT));
                }
                line(ui);
            }
        }
        if let Some(c) = &n.combat {
            combat(ui, c, self.connections.room_damage());
            line(ui);
        }
        if !n.screens.is_empty() {
            ui.label(
                RichText::new("Recorded choices")
                    .font(heading(21.))
                    .color(GOLD),
            );
            ui.horizontal_wrapped(|ui| {
                for (i, s) in n.screens.iter().enumerate() {
                    ui.selectable_value(
                        &mut self.screen,
                        i,
                        format!("{} · {}", i + 1, label(&s.giver)),
                    );
                }
            });
            let index = self.screen.min(n.screens.len() - 1);
            let s = &n.screens[index];
            let recorded = self.connections.prior_menu(index, s);
            let pick = s.pick();
            let plan = PLANS.iter().find(|p| p.aspect == n.aspect);
            let best = if let Some(menu) = recorded {
                menu.best.clone()
            } else {
                plan.and_then(|p| {
                    let mut d = Decision {
                        plan: p.key.into(),
                        kind: kind(&s.giver),
                        options: s.options.clone(),
                        ..Default::default()
                    };
                    for screen in n.screens.iter().take(index) {
                        if let Some(o) = screen.pick() {
                            apply(&mut d.held, o)
                        }
                    }
                    crate::builds::run(p, self.editor.book.selected(), |plan| {
                        d.rank_for(plan).ok().flatten()
                    })
                })
            };
            let build = recorded
                .map(|p| p.build.as_str())
                .or_else(|| {
                    self.editor
                        .book
                        .selected()
                        .filter(|x| x.aspect == n.aspect)
                        .map(|b| b.name.as_str())
                })
                .or_else(|| plan.map(|p| p.name))
                .unwrap_or_default();
            if let Some(room) = s.room {
                ui.label(RichText::new(format!("Location {room}")).color(MUTED));
            }
            for (i, o) in s.options.iter().enumerate() {
                let chosen = pick.is_some_and(|x| std::ptr::eq(x, o));
                Frame::new()
                    .fill(if chosen { JADE } else { PANEL })
                    .inner_margin(10.)
                    .corner_radius(4.)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(46.), Sense::hover());
                            icon(ui, &o.id, r, if chosen { MINT } else { GOLD });
                            ui.label(
                                RichText::new(label(&o.id))
                                    .font(bold(18.))
                                    .color(if chosen { MINT } else { IVORY }),
                            );
                            ui.label(RichText::new(&o.rarity).color(LILAC));
                            if let Some(old) = &o.replaces {
                                ui.label(format!("Replaces {}", label(old)));
                            }
                            if chosen {
                                ui.label(RichText::new("Picked").color(MINT));
                            }
                        });
                        if let Some(value) = recorded
                            .and_then(|p| p.estimates.get(i))
                            .filter(|v| !v.is_empty())
                        {
                            ui.label(RichText::new(value).color(LILAC));
                        }
                        if let Some(b) = &best
                            && b.index == i
                        {
                            ui.label(
                                RichText::new(format!("{}   ·   {}", build, b.reason)).color(GOLD),
                            );
                        }
                    });
            }
            if pick.is_none() {
                ui.label("The checkpoint does not identify a single pick.");
            }
            let note = if recorded.is_some() {
                "Advice as recorded before the pick."
            } else {
                "Build preview based on earlier picks. The original menu was unavailable."
            };
            ui.label(RichText::new(note).size(14.).color(MUTED));
            line(ui);
        } else {
            ui.label("Only a summary survives for this night.");
        }
        ui.label(RichText::new("Loadout").font(heading(21.)).color(GOLD));
        ui.horizontal_wrapped(|ui| {
            for k in n
                .traits
                .iter()
                .filter(|k| k.ends_with("Boon") || k.ends_with("Keepsake") || k.ends_with("Trait"))
            {
                card(ui, k, "", false, 178.).on_hover_text(k);
            }
        });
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
        if let Some(n) = c.taken {
            ui.label(RichText::new(format!("{n:.0} taken")).color(LILAC));
        }
        if let Some(armor) = c.armor.filter(|a| *a > 0) {
            ui.label(format!("{armor} Armor"));
        }
        if let Some((m, max)) = c.mana.zip(c.max_mana) {
            ui.label(format!("{m}/{max} Magick"));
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
        let mut sources: Vec<_> = from.iter().filter(|(_, n)| **n > 0.).collect();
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
            ui.label(RichText::new("This session").color(GOLD));
            for (key, name) in [
                ("Hits", "hits"),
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
