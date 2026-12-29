use super::{App, Tab, art::*};
use crate::{
    builds::{self, Book, Build},
    icons::GODS,
    plans::{self, PLANS, goal_slot, god, label},
};
use egui::*;

#[derive(Default)]
pub(super) struct Editor {
    pub book: Book,
    pub draft: Option<Build>,
    pub editing: Option<usize>,
    pub notice: String,
    pub locked: bool,
    pub filter: Filters,
    pub deity: usize,
    input: String,
    confirm: bool,
    priority: Option<String>,
    browse: Browse,
    pub shift: isize,
    pub focus_save: bool,
    pub focus_catalog: bool,
    pub focus_goal: bool,
}
#[derive(Default, Copy, Clone, PartialEq)]
enum Browse {
    #[default]
    All,
    Fits,
    Core,
    Support,
}
impl Browse {
    fn shows(self, b: &Build, id: &str) -> bool {
        match self {
            Self::All => true,
            Self::Fits => {
                b.replacing(id).is_none() && !b.boons.iter().any(|k| k == id) && b.boons.len() < 8
            }
            Self::Core => goal_slot(id).is_some(),
            Self::Support => goal_slot(id).is_none(),
        }
    }
}
#[derive(Default, Clone)]
pub(super) struct Filters {
    weapon: Option<&'static str>,
    aspect: Option<usize>,
    god: Option<&'static str>,
    mine: bool,
}
impl Editor {
    pub fn load() -> Self {
        match Book::load() {
            Ok(book) => Self {
                book,
                ..Default::default()
            },
            Err(e) => Self {
                locked: true,
                notice: format!("Could not open builds. Saving disabled. {e}"),
                ..Default::default()
            },
        }
    }
    fn start(&mut self, build: Build, editing: Option<usize>) {
        self.draft = Some(build);
        self.editing = editing;
        self.confirm = false;
        self.priority = None;
        self.browse = Browse::All;
        self.shift = 0;
        self.focus_save = false;
        self.focus_catalog = false;
        self.focus_goal = false;
        if !self.locked {
            self.notice.clear();
        }
    }
    pub fn count(&self) -> usize {
        PLANS.len() + self.book.builds.len()
    }
    pub fn entry(&self, i: usize) -> (usize, Option<&Build>) {
        if let Some(b) = i
            .checked_sub(PLANS.len())
            .and_then(|j| self.book.builds.get(j))
        {
            (b.index().unwrap(), Some(b))
        } else {
            (i, None)
        }
    }
    pub fn matches(&self, i: usize) -> bool {
        let (idx, b) = self.entry(i);
        let p = &PLANS[idx];
        let f = &self.filter;
        (!f.mine || b.is_some())
            && f.weapon.is_none_or(|w| p.weapon == w)
            && f.aspect.is_none_or(|a| a == idx)
            && f.god.is_none_or(|g| {
                b.map_or_else(
                    || {
                        p.goals
                            .iter()
                            .any(|goal| goal.1.iter().any(|id| god(id) == Some(g)))
                    },
                    |b| b.boons.iter().any(|id| god(id) == Some(g)),
                )
            })
    }
    pub fn apply_book(&mut self, new: Book) -> bool {
        if self.locked {
            return false;
        }
        match new.save() {
            Ok(()) => {
                self.book = new;
                self.notice.clear();
                true
            }
            Err(e) => {
                self.notice = e.to_string();
                false
            }
        }
    }
}
fn weapons() -> Vec<&'static str> {
    let mut ids = Vec::new();
    for p in PLANS {
        if !ids.contains(&p.weapon) {
            ids.push(p.weapon);
        }
    }
    ids
}
impl App {
    pub fn visible(&self) -> Vec<usize> {
        (0..self.editor.count())
            .filter(|&i| self.editor.matches(i))
            .collect()
    }
    pub fn current_row(&self) -> usize {
        self.editor
            .book
            .active
            .map_or(self.plan, |i| PLANS.len() + i)
    }
    pub fn choose(&mut self, row: usize) {
        let (i, _) = self.editor.entry(row);
        let active = row.checked_sub(PLANS.len());
        if active != self.editor.book.active {
            let mut b = self.editor.book.clone();
            b.active = active;
            if !self.editor.apply_book(b) {
                return;
            }
        }
        self.select(i);
    }
    pub fn move_plan(&mut self, step: isize) {
        let ids = self.visible();
        let pos = ids
            .iter()
            .position(|&i| i == self.current_row())
            .map_or(0, |i| i.saturating_add_signed(step));
        if let Some(&next) = ids.get(pos) {
            self.choose(next);
        }
    }
    pub fn filters(&mut self, ui: &mut Ui) {
        let old = self.visible();
        let f = &mut self.editor.filter;
        let filter_width = ui.available_width();
        ui.vertical(|ui| {
            ComboBox::from_id_salt("weapon filter")
                .selected_text(f.weapon.map_or("All weapons", plans::weapon))
                .width(filter_width)
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_value(&mut f.weapon, None, "All weapons")
                        .changed()
                    {
                        f.aspect = None;
                    }
                    for w in weapons() {
                        if ui
                            .selectable_value(&mut f.weapon, Some(w), plans::weapon(w))
                            .changed()
                        {
                            f.aspect = None;
                        }
                    }
                });
            ComboBox::from_id_salt("aspect filter")
                .selected_text(
                    f.aspect
                        .map_or("All Aspects", |i| plans::aspect(PLANS[i].aspect)),
                )
                .width(filter_width)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut f.aspect, None, "All Aspects");
                    for (i, p) in PLANS
                        .iter()
                        .enumerate()
                        .filter(|(_, p)| f.weapon.is_none_or(|w| w == p.weapon))
                    {
                        ui.selectable_value(
                            &mut f.aspect,
                            Some(i),
                            format!("{} · {}", plans::aspect(p.aspect), plans::weapon(p.weapon)),
                        );
                    }
                });
            ComboBox::from_id_salt("god filter")
                .selected_text(f.god.unwrap_or("All gods"))
                .width(filter_width)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut f.god, None, "All gods");
                    for g in GODS {
                        ui.selectable_value(&mut f.god, Some(g), g);
                    }
                });
            ui.horizontal(|ui| {
                ui.checkbox(&mut f.mine, "Mine");
                if ui.button("Clear").clicked() {
                    *f = Filters::default();
                }
            });
        });
        let ids = self.visible();
        if ids != old
            && !ids.contains(&self.current_row())
            && let Some(&i) = ids.first()
        {
            self.choose(i);
        }
        if ids.is_empty() {
            ui.label(RichText::new("No matches. Clear filters or create a path.").color(GOLD));
        }
    }
    pub fn new_build(&mut self, copy: bool) {
        let p = &PLANS[self.plan];
        let mut b = Build {
            aspect: p.aspect.into(),
            name: format!(
                "{} · {}",
                plans::aspect(p.aspect),
                self.editor.book.builds.len() + 1
            ),
            ..Default::default()
        };
        if copy {
            b.boons = p
                .goals
                .iter()
                .filter_map(|g| {
                    g.1.iter()
                        .find(|id| god(id).is_some())
                        .map(|s| s.to_string())
                })
                .collect();
            b.hammers = p.hammers.iter().map(|s| s.to_string()).collect();
        }
        self.editor.start(b, None);
        self.tab = Tab::Editor;
    }
    pub fn build_actions(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            if ui
                .button(RichText::new("+ New build").color(MINT))
                .clicked()
            {
                self.new_build(false)
            }
            if let Some(b) = self.editor.book.selected() {
                if ui.button("Edit build").clicked() {
                    self.editor.start(b.clone(), self.editor.book.active);
                    self.tab = Tab::Editor;
                }
            } else if ui.button("Copy path").clicked() {
                self.new_build(true)
            }
        });
        if !self.editor.notice.is_empty() {
            ui.colored_label(GOLD, &self.editor.notice);
        }
    }
    pub fn studio(&mut self, ui: &mut Ui) {
        let mut b = self.editor.draft.take().unwrap_or_else(|| Build {
            aspect: PLANS[self.plan].aspect.into(),
            name: "My build".into(),
            ..Default::default()
        });
        let mut index = b.index().unwrap_or(self.plan);
        let mut weapon = PLANS[index].weapon;
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new("Weave a build")
                    .font(heading(25.))
                    .color(GOLD),
            );
            ui.add(
                TextEdit::singleline(&mut b.name)
                    .desired_width(176.)
                    .char_limit(32)
                    .hint_text("Build name"),
            );
            let save = ui.button(RichText::new("Save & use").color(MINT));
            if std::mem::take(&mut self.editor.focus_save) {
                save.request_focus();
                save.scroll_to_me(Some(Align::Center));
            }
            if save.clicked() {
                let mut book = self.editor.book.clone();
                let i = self.editor.editing.unwrap_or(book.builds.len());
                if i == book.builds.len() {
                    book.builds.push(b.clone());
                } else {
                    book.builds[i] = b.clone();
                }
                book.active = Some(i);
                if self.editor.apply_book(book) {
                    self.editor.filter = Default::default();
                    self.select(index);
                    self.tab = Tab::Builds;
                    self.editor.editing = None;
                }
            }
            if ui.button("Cancel").clicked() {
                self.tab = Tab::Builds;
            }
            if let Some(i) = self.editor.editing
                && ui
                    .button(if self.editor.confirm {
                        "Confirm delete"
                    } else {
                        "Delete"
                    })
                    .clicked()
            {
                if self.editor.confirm {
                    let mut book = self.editor.book.clone();
                    book.builds.remove(i);
                    book.active = None;
                    if self.editor.apply_book(book) {
                        self.editor.editing = None;
                        self.select(index);
                        self.tab = Tab::Builds;
                    }
                } else {
                    self.editor.confirm = true;
                }
            }
        });
        if self.tab != Tab::Editor {
            return;
        }
        ui.horizontal_wrapped(|ui| {
            for w in weapons() {
                ui.selectable_value(&mut weapon, w, plans::weapon(w));
            }
        });
        if weapon != PLANS[index].weapon {
            index = PLANS.iter().position(|p| p.weapon == weapon).unwrap();
            b.hammers.clear();
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Aspect").color(MUTED));
            for (i, p) in PLANS.iter().enumerate().filter(|(_, p)| p.weapon == weapon) {
                ui.selectable_value(&mut index, i, plans::aspect(p.aspect));
            }
        });
        b.aspect = PLANS[index].aspect.into();
        line(ui);
        if !self.editor.notice.is_empty() {
            ui.colored_label(GOLD, &self.editor.notice);
        }
        let width = ui.available_width();
        let cols = ((width + 8.) / 205.).floor().clamp(1., 4.);
        let w = (width + 8.) / cols - 8.;
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(format!(
                    "Priority  ·  {} / 8   ·   Hammers  {} / 2",
                    b.boons.len(),
                    b.hammers.len()
                ))
                .font(heading(19.))
                .color(MINT),
            );
            ui.label(
                RichText::new("Select a goal to move or remove it.")
                    .size(14.)
                    .color(MUTED),
            );
        });
        let move_by = std::mem::take(&mut self.editor.shift);
        if move_by != 0 || self.editor.focus_goal {
            self.editor.focus_goal = true;
            if self.editor.priority.is_none() {
                self.editor.priority = b.boons.first().or_else(|| b.hammers.first()).cloned();
            }
            if let Some(target) = &self.editor.priority {
                b.shift(target, move_by);
            } else {
                self.editor.focus_catalog = true;
            }
        }
        let mut focus_goal = std::mem::take(&mut self.editor.focus_goal);
        ui.horizontal_wrapped(|ui| {
            for (items, kind) in [(&b.boons, "Support"), (&b.hammers, "Hammer")] {
                for (i, id) in items.iter().enumerate() {
                    let selected = self.editor.priority.as_ref() == Some(id);
                    let response = card(
                        ui,
                        id,
                        &format!("{}   {}", i + 1, goal_slot(id).unwrap_or(kind)),
                        selected,
                        w,
                    );
                    if focus_goal && selected {
                        response.request_focus();
                        response.scroll_to_me(Some(Align::Center));
                        focus_goal = false;
                    }
                    if response.clicked() {
                        self.editor.priority = (!selected).then(|| id.clone());
                    }
                }
            }
            if b.boons.is_empty() {
                ui.label(RichText::new(PLANS[index].play).color(IVORY));
            }
        });
        let mut shift = 0;
        if let Some(id) = self.editor.priority.clone() {
            let hammer = b.hammers.contains(&id);
            let list = if hammer { &b.hammers } else { &b.boons };
            if let Some(i) = list.iter().position(|v| v == &id) {
                let mut remove = false;
                ui.horizontal_wrapped(|ui| {
                    ui.colored_label(MINT, label(&id));
                    if ui.add_enabled(i > 0, Button::new("Earlier")).clicked() {
                        shift = -1;
                    }
                    if ui
                        .add_enabled(i + 1 < list.len(), Button::new("Later"))
                        .clicked()
                    {
                        shift = 1;
                    }
                    remove = ui.button("Remove").clicked();
                });
                if remove {
                    b.toggle(&id, hammer);
                    self.editor.priority = None;
                } else if shift != 0 {
                    b.shift(&id, shift);
                }
            } else {
                self.editor.priority = None;
            }
        }
        if b.boons.len() < 8 {
            ui.label(
                RichText::new("Suggested next")
                    .font(heading(19.))
                    .color(GOLD),
            );
            ui.horizontal_wrapped(|ui| {
                for (id, why) in b.suggest() {
                    let detail = format!(
                        "{} · {}",
                        god(&id).unwrap_or_default(),
                        goal_slot(&id).unwrap_or("Support")
                    );
                    if card(ui, &id, &detail, false, w)
                        .on_hover_text(why)
                        .clicked()
                    {
                        b.toggle(&id, false)
                    }
                }
            });
        }
        line(ui);
        ui.horizontal_wrapped(|ui| {
            for (i, g) in GODS.into_iter().chain(["Hammer"]).enumerate() {
                ui.selectable_value(&mut self.editor.deity, i, g);
            }
        });
        let hammer = self.editor.deity == GODS.len();
        let mut ids: Vec<_> = if hammer {
            builds::hammers(&PLANS[index])
        } else {
            builds::options()
                .into_iter()
                .filter(|id| god(id) == Some(GODS[self.editor.deity]))
                .collect()
        };
        ids.sort_by_key(|s| (goal_slot(s).is_none(), label(s)));
        if !hammer {
            ui.horizontal_wrapped(|ui| {
                for (kind, title) in [
                    (Browse::All, "All"),
                    (Browse::Fits, "Fits"),
                    (Browse::Core, "Core"),
                    (Browse::Support, "Support"),
                ] {
                    ui.selectable_value(&mut self.editor.browse, kind, title);
                }
            });
            ids.retain(|id| self.editor.browse.shows(&b, id));
        }
        let mut jump = std::mem::take(&mut self.editor.focus_catalog);
        if ids.is_empty() {
            ui.label(if !hammer && self.editor.browse != Browse::All {
                "No matching boons. Try All."
            } else {
                "Install Hades II to browse more boons."
            });
        }
        ui.horizontal_wrapped(|ui| {
            for id in ids {
                let selected = b.boons.contains(&id) || b.hammers.contains(&id);
                let slot = if hammer {
                    "Hammer"
                } else {
                    goal_slot(&id).unwrap_or("Support")
                };
                let swap = (!hammer).then(|| b.replacing(&id)).flatten();
                let full = !selected
                    && swap.is_none()
                    && if hammer {
                        b.hammers.len() >= 2
                    } else {
                        b.boons.len() >= 8
                    };
                let detail = if full {
                    "Full · remove a goal".into()
                } else if let Some(old) = swap {
                    format!("Swap {}", label(old))
                } else if selected {
                    format!("{slot} · remove")
                } else {
                    slot.into()
                };
                let response = card(ui, &id, &detail, selected, w);
                if jump {
                    jump = false;
                    response.request_focus();
                    response.scroll_to_me(Some(Align::Center));
                }
                if response.clicked() && !full {
                    b.toggle(&id, hammer);
                }
            }
        });
        line(ui);
        ui.collapsing(RichText::new("Import or share").font(heading(18.)), |ui| {
            ui.label("BrokenBuilds Boon Synergy Explorer link or Buddy JSON");
            ui.add(
                TextEdit::multiline(&mut self.editor.input)
                    .desired_width(f32::INFINITY)
                    .char_limit(16384)
                    .desired_rows(2),
            );
            ui.horizontal_wrapped(|ui| {
                if ui.button("Load as new draft").clicked() {
                    match builds::import(&self.editor.input, index) {
                        Ok(draft) => {
                            b = draft;
                            self.editor.start(b.clone(), None);
                        }
                        Err(e) => self.editor.notice = e.to_string(),
                    }
                }
                if ui.button("Copy JSON").clicked() {
                    self.editor.input = serde_json::to_string(&b).unwrap();
                    ui.ctx().copy_text(self.editor.input.clone());
                }
            });
        });
        self.editor.draft = Some(b);
    }
}

#[test]
fn fits_filter_protects_existing_slots_and_hides_duplicates() {
    let b = Build {
        boons: vec!["ZeusWeaponBoon".into(), "ArmorBoon".into()],
        ..Default::default()
    };
    assert!(!Browse::Fits.shows(&b, "ApolloWeaponBoon"));
    assert!(!Browse::Fits.shows(&b, "ArmorBoon"));
    assert!(Browse::Fits.shows(&b, "ApolloSpecialBoon"));
    assert!(Browse::Support.shows(&b, "ArmorBoon"));
    assert!(!Browse::Core.shows(&b, "ArmorBoon"));
}
