use super::{App, art::*};
use crate::{
    advisor::{Decision, Kind, apply, has, satisfied},
    model::Offer,
    plans::{self, PLANS, Plan, god, label},
};
use egui::*;

fn choices(p: &Plan, kind: Kind) -> Vec<String> {
    let mut ids = Vec::new();
    let mut add = |id: String| {
        if !ids.contains(&id) {
            ids.push(id)
        }
    };
    match kind {
        Kind::Door | Kind::Shop => {
            for goal in p.goals {
                for id in goal.1 {
                    if let Some(g) = god(id) {
                        add(format!("{g}Upgrade"))
                    }
                }
            }
            for id in [
                "WeaponUpgrade",
                "MaxHealthDrop",
                "StackUpgrade",
                "MaxManaDrop",
                "Shop",
                "RoomMoneyDrop",
            ] {
                add(id.into())
            }
        }
        Kind::Hammer => {
            for id in p.hammers {
                add((*id).into())
            }
        }
        _ => {
            for goal in p.goals {
                for id in goal.1 {
                    add((*id).into());
                }
            }
            if let Some((duo, _, _)) = p.duo {
                add(duo.into())
            }
        }
    }
    ids
}
impl App {
    pub(super) fn set_kind(&mut self, kind: Kind) {
        self.kind = kind;
        let ids = crate::builds::run(&PLANS[self.plan], self.editor.book.selected(), |p| {
            choices(p, kind)
        });
        self.choice = [
            ids.first().cloned().unwrap_or_default(),
            if kind == Kind::Door || kind == Kind::Shop {
                "StackUpgrade".into()
            } else {
                ids.get(1).cloned().unwrap_or_default()
            },
        ]
    }
    pub(super) fn planner(&mut self, ui: &mut Ui) {
        let custom = self.editor.book.selected().cloned();
        crate::builds::run(&PLANS[self.plan], custom.as_ref(), |plan| {
            self.show_plan(ui, plan)
        });
    }
    fn show_plan(&mut self, ui: &mut Ui, plan: &Plan) {
        let wide = ui.available_width() > 660.;
        let w = ui.available_width();
        let (r, _) =
            ui.allocate_exact_size(vec2(w, if wide { 133. } else { 138. }), Sense::hover());
        let p = ui.painter_at(r);
        sky(&p, r);
        if wide {
            moon(&p, r.right_center() - vec2(90., 0.), 56.);
        }
        p.rect_stroke(r, 3., Stroke::new(1_f32, LINE), StrokeKind::Inside);
        let left = r.left() + 16.;
        p.text(
            pos2(left, r.top() + 10.),
            Align2::LEFT_TOP,
            format!(
                "{}    /    Aspect of {}",
                plans::weapon(plan.weapon),
                plans::aspect(plan.aspect)
            ),
            bold(15.),
            MINT,
        );
        let font = heading(if wide { 37. } else { 29. });
        let space = w - if wide { 206. } else { 28. };
        let size = p
            .layout_no_wrap(plan.name.into(), font.clone(), IVORY)
            .size()
            .x;
        p.text(
            pos2(left, r.top() + 30.),
            Align2::LEFT_TOP,
            plan.name,
            heading(font.size * (space / size).min(1.)),
            IVORY,
        );
        let wrap = w - if wide { 206. } else { 28. };
        let galley = p.layout(
            plan.play.to_owned(),
            FontId::proportional(if wide { 16. } else { 15. }),
            MUTED,
            wrap,
        );
        p.galley(
            pos2(left, r.top() + if wide { 76. } else { 67. }),
            galley,
            MUTED,
        );
        ui.add_space(2.);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Build path").font(heading(23.)).color(GOLD));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button("Reset").clicked() {
                    self.select(self.plan)
                }
                if let Some(n) = &self.profile.current
                    && n.aspect == plan.aspect
                    && ui.button("Use checkpoint").clicked()
                {
                    self.held = n.traits.clone()
                }
            });
        });
        for (i, g) in plan.goals.iter().enumerate() {
            self.goal(ui, i + 1, g.0, g.1)
        }
        self.goal(ui, plan.goals.len() + 1, "Daedalus Hammer", plan.hammers);
        if let Some((duo, _, _)) = plan.duo {
            let count = plan.goals[..2]
                .iter()
                .filter(|g| satisfied(&self.held, g.1))
                .count();
            let msg = match count {
                2 => "Both requirements met. A Duo offer is possible.",
                1 => "One more requirement for the Duo.",
                _ => "Find one boon from each of the first two groups.",
            };
            ui.label(
                RichText::new(format!("{}    ·    {msg}", label(duo)))
                    .color(if count == 2 { MINT } else { GOLD })
                    .font(bold(15.)),
            );
        }
        line(ui);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Compare").font(heading(22.)).color(GOLD));
            for (k, name) in [
                (Kind::Door, "Doors"),
                (Kind::Boon, "Boons"),
                (Kind::Hammer, "Hammers"),
                (Kind::Pom, "Poms"),
                (Kind::Shop, "Shop"),
            ] {
                if ui.selectable_label(k == self.kind, name).clicked() {
                    self.set_kind(k);
                }
            }
            if matches!(self.kind, Kind::Door | Kind::Shop) {
                ui.checkbox(&mut self.low, "Low health");
            }
            if self.kind == Kind::Boon {
                ui.checkbox(&mut self.origination, "Origination");
            }
        });
        let mut ids = choices(plan, self.kind);
        if ids.len() < 2 {
            ui.label("Add another target to compare.");
            return;
        }
        if self.kind == Kind::Pom {
            ids.retain(|id| has(&self.held, id));
            if ids.len() < 2 {
                ui.label(
                    "Mark at least two boons in the build path to compare their Pom priority.",
                );
                return;
            }
            for i in 0..2 {
                if !ids.contains(&self.choice[i]) {
                    self.choice[i] = ids
                        .iter()
                        .find(|id| **id != self.choice[1 - i])
                        .unwrap()
                        .clone();
                }
            }
        }
        if self.kind == Kind::Shop {
            ui.horizontal_wrapped(|ui| {
                ui.label("Gold");
                ui.add(DragValue::new(&mut self.budget).range(0..=99999));
                for (i, cost) in self.costs.iter_mut().enumerate() {
                    ui.label(if i == 0 { "Left price" } else { "Right price" });
                    ui.add(DragValue::new(cost).range(0..=99999));
                }
            });
        }
        ui.horizontal_top(|ui| {
            let width = (ui.available_width() - 24.) / 2.;
            for (i, option) in self.choice.iter_mut().enumerate() {
                ComboBox::from_id_salt(("option", i))
                    .width(width)
                    .selected_text(label(option))
                    .show_ui(ui, |ui| {
                        for id in &ids {
                            ui.selectable_value(option, id.clone(), label(id));
                        }
                    });
            }
        });
        let d = Decision {
            plan: plan.key.into(),
            kind: self.kind,
            held: self.held.clone(),
            options: self.choice.iter().map(|k| Offer::new(k)).collect(),
            health: self.low.then_some([20, 100]),
            gold: Some(self.budget),
            prices: self.costs.to_vec(),
            origination: self.origination || has(&self.held, "EffectVulnerabilityMetaUpgrade"),
            ..Default::default()
        };
        Frame::new()
            .fill(JADE)
            .inner_margin(10.)
            .corner_radius(4.)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                if let Ok(Some(best)) = d.rank_for(plan) {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(best.title).color(MINT).font(heading(18.)));
                        ui.label(best.reason);
                    });
                } else {
                    ui.label("No clear preference for this loadout.");
                }
            });
    }
    fn goal(&mut self, ui: &mut Ui, num: usize, why: &str, ids: &[&str]) {
        let got = satisfied(&self.held, ids);
        Frame::new()
            .fill(if got { JADE } else { PANEL })
            .inner_margin(Margin::symmetric(10, 4))
            .corner_radius(4.)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(21., 21.), Sense::hover());
                    diamond(
                        ui.painter(),
                        r.center(),
                        10.,
                        if got { MINT } else { LILAC },
                        got,
                    );
                    if !got {
                        ui.painter()
                            .text(r.center(), Align2::CENTER_CENTER, num, bold(13.), IVORY);
                    }
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(why)
                                .color(if got { MINT } else { IVORY })
                                .font(heading(17.)),
                        );
                        ui.spacing_mut().item_spacing = vec2(6., 3.);
                        ui.spacing_mut().button_padding = vec2(9., 3.);
                        ui.horizontal_wrapped(|ui| {
                            for id in ids {
                                let selected = has(&self.held, id);
                                let w = (ui.available_width() + ui.cursor().min.x
                                    - ui.min_rect().left())
                                .min(184.);
                                if card(ui, id, "", selected, w).clicked() {
                                    if selected {
                                        self.held.retain(|k| k != id)
                                    } else {
                                        apply(&mut self.held, &Offer::new(id))
                                    }
                                }
                            }
                        });
                    });
                });
            });
    }
}
