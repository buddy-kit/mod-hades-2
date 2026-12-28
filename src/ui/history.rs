use super::{App, art::*};
use crate::{
    advisor::{Decision, apply},
    plans::{self, PLANS, label},
    replay::kind,
};
use egui::*;
impl App {
    pub(super) fn history(&mut self, ui: &mut Ui) {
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
        let t = n
            .seconds
            .map(|s| format!("{}:{:02}", s / 60, s % 60))
            .unwrap_or_else(|| "—".into());
        ui.label(
            RichText::new(format!("Night {}   ·   {}", n.number, n.route))
                .font(heading(27.))
                .color(GOLD),
        );
        ui.label(
            RichText::new(format!(
                "{}    /    {}",
                plans::weapon(&n.weapon),
                plans::aspect(&n.aspect)
            ))
            .font(heading(19.))
            .color(MINT),
        );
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
            let s = &n.screens[self.screen.min(n.screens.len() - 1)];
            let pick = s.pick();
            let plan = PLANS.iter().find(|p| p.aspect == n.aspect);
            let best = plan.and_then(|p| {
                let mut d = Decision {
                    plan: p.key.into(),
                    kind: kind(&s.giver),
                    options: s.options.clone(),
                    ..Default::default()
                };
                for screen in n.screens.iter().take(self.screen) {
                    if let Some(o) = screen.pick() {
                        apply(&mut d.held, o)
                    }
                }
                crate::builds::run(p, self.editor.book.selected(), |plan| {
                    d.rank_for(plan).ok().flatten()
                })
            });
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
                        if let Some(b) = &best
                            && b.index == i
                        {
                            ui.label(
                                RichText::new(format!(
                                    "{}   ·   {}",
                                    self.editor
                                        .book
                                        .selected()
                                        .filter(|x| x.aspect == n.aspect)
                                        .map_or(plan.unwrap().name, |b| b.name.as_str()),
                                    b.reason
                                ))
                                .color(GOLD),
                            );
                        }
                    });
            }
            if pick.is_none() {
                ui.label("The checkpoint does not identify a single pick.");
            }
            ui.label(RichText::new("Replay uses earlier recorded picks only. Unrecorded changes and rerolls are unknown.").size(14.).color(MUTED));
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
