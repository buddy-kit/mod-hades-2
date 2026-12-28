use super::*;
use crate::live::Prompt;

pub(super) struct Review {
    title: String,
    menu: Prompt,
    picked: Option<usize>,
    recorded: bool,
}

impl App {
    pub(super) fn choices(&mut self, ui: &mut Ui, n: &Night) {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Choices").font(heading(19.)).color(GOLD));
            for (i, s) in n.screens.iter().enumerate() {
                let id = s.pick().map_or(&s.giver, |p| &p.id);
                let (r, response) = ui.allocate_exact_size(Vec2::splat(35.), Sense::click());
                let selected = self.screen == i;
                icon(ui, id, r, if selected { MINT } else { LINE });
                if selected || response.hovered() {
                    ui.painter().rect_stroke(
                        r.expand(1.),
                        6.,
                        Stroke::new(2_f32, if selected { MINT } else { GOLD }),
                        StrokeKind::Inside,
                    );
                }
                if response
                    .on_hover_text(format!("{} · {} · {}", i + 1, label(&s.giver), label(id)))
                    .clicked()
                {
                    self.screen = i;
                }
            }
            if n.live.as_ref().is_some_and(|l| l.prompt.is_some()) {
                ui.selectable_value(&mut self.screen, n.screens.len(), "Current offer");
            }
        });
    }

    pub(super) fn review(&self, n: &Night) -> Option<Review> {
        if self.screen >= n.screens.len()
            && let Some(p) = n.live.as_ref().and_then(|l| l.prompt.as_ref())
        {
            return Some(Review {
                title: p.title().into(),
                menu: p.clone(),
                picked: self.connections.pick_badge(),
                recorded: true,
            });
        }
        let index = self.screen.min(n.screens.len().saturating_sub(1));
        let s = n.screens.get(index)?;
        let picked = s
            .pick()
            .and_then(|pick| s.options.iter().position(|o| std::ptr::eq(pick, o)));
        let title = format!(
            "{}{}",
            label(&s.giver),
            s.room
                .map_or_else(String::new, |v| format!("  ·  Room {v}"))
        );
        if let Some(p) = self.connections.prior_menu(index, s) {
            return Some(Review {
                title,
                menu: p.clone(),
                picked,
                recorded: true,
            });
        }
        // Older checkpoints have rows and picks, but no original recommendation.
        let mut menu = Prompt {
            decision: Decision {
                kind: kind(&s.giver),
                options: s.options.clone(),
                ..Default::default()
            },
            ..Default::default()
        };
        if let Some(plan) = PLANS.iter().find(|p| p.aspect == n.aspect) {
            for o in &mut menu.decision.options {
                o.chosen = None;
            }
            menu.decision.plan = plan.key.into();
            for screen in &n.screens[..index] {
                if let Some(o) = screen.pick() {
                    apply(&mut menu.decision.held, o);
                }
            }
            crate::builds::run(plan, self.editor.book.selected(), |p| {
                menu.build = p.name.into();
                menu.best = menu.decision.rank_for(p).ok().flatten();
            });
        }
        Some(Review {
            title,
            menu,
            picked,
            recorded: false,
        })
    }
}

impl Review {
    pub(super) fn dock(&self, ui: &mut Ui, area: &mut Rect) -> bool {
        let mut probe = ui.new_child(
            UiBuilder::new()
                .id_salt("offer-height")
                .max_rect(*area)
                .invisible(),
        );
        self.show(&mut probe);
        let height = probe.min_rect().height().ceil();
        if height > area.height() * 0.5 {
            return false;
        }
        let mut dock = *area;
        dock.min.y = dock.bottom() - height;
        area.max.y = dock.top() - 8.;
        ui.scope_builder(UiBuilder::new().max_rect(dock), |ui| self.show(ui));
        true
    }
    pub(super) fn show(&self, ui: &mut Ui) {
        let p = &self.menu;
        Frame::new()
            .fill(PANEL)
            .stroke(Stroke::new(1_f32, LINE))
            .corner_radius(3.)
            .inner_margin(10.)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing = vec2(7., 4.);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(&self.title).font(heading(19.)).color(GOLD));
                    let source = if self.recorded {
                        "Recorded advice"
                    } else {
                        "Build preview"
                    };
                    let caption = if p.build.is_empty() {
                        if self.recorded {
                            "Recorded offer"
                        } else {
                            "Saved offer"
                        }
                        .to_owned()
                    } else {
                        format!("{source} · {}", p.build)
                    };
                    ui.label(RichText::new(caption).size(14.).color(MUTED));
                });
                for (i, o) in p.decision.options.iter().enumerate() {
                    let picked = self.picked == Some(i);
                    let suggested = p.best.as_ref().is_some_and(|a| a.index == i);
                    let tint = if picked {
                        MINT
                    } else if suggested {
                        GOLD
                    } else {
                        LINE
                    };
                    Frame::new()
                        .fill(if picked { JADE } else { INK })
                        .inner_margin(4.)
                        .corner_radius(4.)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                let (r, _) =
                                    ui.allocate_exact_size(Vec2::splat(32.), Sense::hover());
                                icon(ui, &o.id, r, tint);
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.;
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(
                                            RichText::new(label(&o.id))
                                                .font(bold(16.))
                                                .color(IVORY),
                                        );
                                        if suggested {
                                            ui.label(
                                                RichText::new("Suggested")
                                                    .font(bold(14.))
                                                    .color(GOLD),
                                            );
                                        }
                                        if picked {
                                            ui.label(
                                                RichText::new("Picked").font(bold(14.)).color(MINT),
                                            );
                                        }
                                    });
                                    let detail = p.row_detail(i, false);
                                    if !detail.is_empty() {
                                        ui.label(RichText::new(detail).size(13.).color(LILAC));
                                    }
                                });
                            });
                        });
                }
                if let Some(reason) = p.best.as_ref().map(|a| &a.reason).or(p.hint.as_ref()) {
                    ui.label(RichText::new(reason).size(15.).color(GOLD));
                }
                if !self.recorded {
                    ui.label(
                        RichText::new(
                            "Original advice unavailable. Preview uses earlier picks only.",
                        )
                        .size(13.)
                        .color(MUTED),
                    );
                }
            });
    }
}
