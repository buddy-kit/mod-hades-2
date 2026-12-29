use super::{App, art::*};
use egui::*;

#[derive(Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(super) enum Section {
    #[default]
    General,
    Connections,
    Game,
}
const TABS: [(Section, &str); 3] = [
    (Section::General, "General"),
    (Section::Connections, "Connections"),
    (Section::Game, "Hades II"),
];

#[test]
fn display_tabs_fit_handheld_and_desktop() {
    let ctx = Context::default();
    setup(&ctx);
    for width in [360., 480., 780.] {
        let raw = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 120.))),
            ..Default::default()
        };
        let frame = ctx.run(raw, |ctx| {
            CentralPanel::default().show(ctx, |ui| Settings::default().tabs(ui));
        });
        let mut labels = vec![];
        for item in frame.shapes {
            if let Shape::Text(t) = item.shape {
                assert_eq!(
                    t.galley.job.sections[0].format.font_id.family,
                    heading(19.).family
                );
                assert!(t.galley.size().x + 8. <= (width - 16.) / 3.);
                labels.push(t.galley.text().to_owned());
            }
        }
        assert_eq!(labels, TABS.map(|(_, name)| name));
    }
}

#[derive(Default)]
pub(super) struct Settings {
    section: Section,
    focus: [Option<Id>; 3],
    rows: Vec<Id>,
    reveal: bool,
    delta: isize,
    accept: bool,
    guide: bool,
    paths: bool,
    device_id: bool,
    pub direction: Option<FocusDirection>,
}

pub(super) fn group(ui: &mut Ui, title: &str) {
    ui.add_space(8.);
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).font(heading(20.)).color(GOLD));
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 12.), Sense::hover());
        ui.painter()
            .hline(r.x_range(), r.center().y, Stroke::new(1_f32, LINE));
    });
}
pub(super) fn note(ui: &mut Ui, text: impl Into<String>) {
    ui.label(RichText::new(text).size(15.).color(MUTED));
}
impl Settings {
    pub fn switch(&mut self, ctx: &Context, section: Section) {
        ctx.memory_mut(|m| m.stop_text_input());
        self.section = section;
        self.reveal = true;
        self.rows.clear();
        self.accept = false;
        self.delta = 0;
        self.direction = None;
    }
    pub fn cycle(&mut self, ctx: &Context, step: isize) {
        let next = (self.section as isize + step).rem_euclid(TABS.len() as isize);
        self.switch(ctx, TABS[next as usize].0);
    }
    fn tabs(&mut self, ui: &mut Ui) {
        let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.), Sense::hover());
        let w = bar.width() / 3.;
        for (i, (section, name)) in TABS.into_iter().enumerate() {
            let r = Rect::from_min_size(bar.min + vec2(i as f32 * w, 0.), vec2(w, bar.height()))
                .shrink2(vec2(2., 0.));
            let response = ui
                .interact(r, ui.id().with(section), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            if response.clicked() {
                self.switch(ui.ctx(), section);
            }
            let active = section == self.section;
            let p = ui.painter();
            p.rect_filled(
                r,
                5.,
                if active {
                    JADE
                } else if response.hovered() {
                    LINE
                } else {
                    PANEL
                },
            );
            p.text(
                r.center(),
                Align2::CENTER_CENTER,
                name,
                heading(if w < 130. { 16. } else { 19. }),
                if active { MINT } else { IVORY },
            );
            if active {
                p.hline(
                    r.x_range().shrink(8.),
                    r.bottom() - 1.,
                    Stroke::new(2_f32, MINT),
                );
            }
        }
    }
    fn begin(&mut self, ctx: &Context) {
        let blocked = Popup::is_any_open(ctx);
        if !blocked {
            let step = ctx.input(|i| {
                isize::from(i.key_pressed(Key::PageDown)) - isize::from(i.key_pressed(Key::PageUp))
            });
            if step != 0 {
                self.cycle(ctx, step);
            }
        }
        let direction = self.direction.take();
        if !blocked {
            ctx.memory_mut(|m| m.move_focus(FocusDirection::None));
        }
        let pressed = |key| !blocked && ctx.input(|i| i.key_pressed(key));
        let dy =
            isize::from(pressed(Key::ArrowDown) || matches!(direction, Some(FocusDirection::Down)))
                - isize::from(
                    pressed(Key::ArrowUp) || matches!(direction, Some(FocusDirection::Up)),
                );
        self.delta = isize::from(
            pressed(Key::ArrowRight) || matches!(direction, Some(FocusDirection::Right)),
        ) - isize::from(
            pressed(Key::ArrowLeft) || matches!(direction, Some(FocusDirection::Left)),
        );
        let selected = &mut self.focus[self.section as usize];
        if dy != 0 && !self.rows.is_empty() {
            let old = self
                .rows
                .iter()
                .position(|id| Some(*id) == *selected)
                .unwrap_or_default();
            *selected = Some(self.rows[old.saturating_add_signed(dy).min(self.rows.len() - 1)]);
            ctx.memory_mut(|m| m.stop_text_input());
            self.reveal = true;
        }
        self.accept = pressed(Key::Enter) && dy == 0 && !self.rows.is_empty();
        self.rows.clear();
    }
    fn track(&mut self, id: Id, r: &Response) -> bool {
        if !r.enabled() {
            return false;
        }
        self.rows.push(id);
        let focus = &mut self.focus[self.section as usize];
        if focus.is_none() || r.clicked_by(PointerButton::Primary) {
            *focus = Some(id);
        }
        let selected = *focus == Some(id);
        if selected && self.reveal {
            r.scroll_to_me(None);
            self.reveal = false;
        }
        selected
    }
    pub fn action(&mut self, ui: &mut Ui, label: &str, value: &str) -> bool {
        self.row(ui, label, value, false) != 0
    }
    fn row(&mut self, ui: &mut Ui, label: &str, value: &str, adjust: bool) -> isize {
        let id = ui.id().with(label);
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 46.), Sense::hover());
        let response = ui
            .interact(r, id, Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        let selected = self.track(id, &response);
        let p = ui.painter_at(r);
        let color = if selected { MINT } else { IVORY };
        p.rect_filled(
            r,
            6.,
            if selected {
                JADE
            } else if response.hovered() {
                LINE
            } else {
                PANEL
            },
        );
        if selected {
            p.rect_stroke(r, 6., Stroke::new(1_f32, MINT), StrokeKind::Inside);
            diamond(&p, r.left_center() + vec2(16., 0.), 5., MINT, true);
        }
        let v = if adjust {
            format!("‹      {value}      ›")
        } else {
            value.into()
        };
        let value_width = p
            .text(
                r.right_center() - vec2(16., 0.),
                Align2::RIGHT_CENTER,
                v,
                bold(16.),
                if selected { MINT } else { GOLD },
            )
            .width();
        let mut left = r;
        left.max.x -= value_width + 28.;
        ui.painter_at(left).text(
            r.left_center() + vec2(31., 0.),
            Align2::LEFT_CENTER,
            label,
            heading(17.),
            color,
        );
        if !response.enabled() {
            return 0;
        }
        if response.clicked_by(PointerButton::Primary) {
            if adjust
                && response
                    .interact_pointer_pos()
                    .is_some_and(|pos| pos.x < r.right() - 16. - value_width / 2.)
            {
                return -1;
            }
            return 1;
        }
        if selected && adjust && self.delta != 0 {
            return self.delta;
        }
        isize::from(selected && self.accept)
    }
    fn finish(&mut self) {
        let selected = &mut self.focus[self.section as usize];
        if selected.is_some_and(|id| !self.rows.contains(&id)) {
            *selected = self.rows.first().copied();
            self.reveal = true;
        }
    }
    pub fn identity(&mut self, ui: &mut Ui, name: &str, id: &str) {
        if self.action(
            ui,
            "This device",
            if self.device_id { "Hide ID" } else { "Show ID" },
        ) {
            self.device_id = !self.device_id;
        }
        if self.device_id {
            note(ui, name);
            ui.add(
                Label::new(RichText::new(id).monospace().size(13.))
                    .wrap()
                    .selectable(true),
            );
            if self.action(ui, "Copy device ID", "Copy") {
                ui.ctx().copy_text(id.into());
            }
        }
    }
    pub fn pair_field(&mut self, ui: &mut Ui, code: &mut String) {
        let id = ui.id().with("pair-code");
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 46.), Sense::hover());
        ui.painter().rect_filled(rect, 6., PANEL);
        let response = ui.put(
            Rect::from_center_size(rect.right_center() - vec2(88., 0.), vec2(148., 30.)),
            TextEdit::singleline(code)
                .id(id)
                .hint_text("ABCD-EFGH")
                .char_limit(9)
                .font(bold(17.)),
        );
        let selected = self.track(id, &response);
        if selected {
            ui.painter()
                .rect_stroke(rect, 6., Stroke::new(1_f32, MINT), StrokeKind::Inside);
            if !response.has_focus() && (self.accept || !ui.ctx().wants_keyboard_input()) {
                response.request_focus();
            }
        }
        ui.painter().text(
            rect.left_center() + vec2(31., 0.),
            Align2::LEFT_CENTER,
            "Pairing code",
            heading(17.),
            if selected { MINT } else { IVORY },
        );
    }
    fn general(&mut self, ui: &mut Ui) {
        group(ui, "Buddy");
        if let Some(mut prefs) = buddy_plugin_api::general(ui.ctx()) {
            let old = prefs;
            let step = self.row(
                ui,
                "Interface scale",
                &format!("{}%", prefs.percent()),
                true,
            );
            prefs.scale_step = (prefs.scale_step + step as i8).clamp(-2, 4);
            let beta = self.row(
                ui,
                "Include prereleases",
                if prefs.prerelease { "On" } else { "Off" },
                true,
            );
            if beta != 0 {
                prefs.prerelease = !prefs.prerelease;
            }
            if prefs != old {
                buddy_plugin_api::update_general(ui.ctx(), prefs);
            }
            note(ui, "These preferences apply to all games in Buddy.");
        }
        if buddy_plugin_api::window_mode(ui.ctx()).is_some()
            && self.action(ui, "Manage games", "Open  ›")
        {
            buddy_plugin_api::open_games(ui.ctx());
        }
        if let Some(mode) = buddy_plugin_api::network_mode(ui.ctx())
            && self.action(ui, "Networking", mode.label())
        {
            buddy_plugin_api::open_network(ui.ctx());
        }
        group(ui, "Controls");
        if self.action(
            ui,
            "Controller guide",
            if self.guide { "Hide" } else { "Show" },
        ) {
            self.guide = !self.guide;
        }
        if self.guide {
            note(
                ui,
                "Bumpers switch pages outside the editor. Triggers browse runs, sections, builds or gods.",
            );
            note(
                ui,
                "Run History · R3 filters events. L3 opens analysis. D-pad up and down jump between offers or, in analysis, rooms. Back closes analysis before following the latest event.",
            );
            note(
                ui,
                "Editor · L3 goes to your goals. Select a goal and use the bumpers to reorder it. The top button focuses Save & use. Confirm to save.",
            );
            note(
                ui,
                "Use the D-pad to move or adjust a value. The left stick points and the right stick scrolls. Use the controller keyboard to enter a pairing code.",
            );
        }
        note(
            ui,
            "Page Up / Down changes sections. Arrows move or adjust. Enter selects.",
        );
        ui.add_space(8.);
        line(ui);
        ui.vertical_centered(|ui| {
            ui.label(
                RichText::new(format!(
                    "Hades II   ·   {}      /      Buddy",
                    env!("CARGO_PKG_VERSION")
                ))
                .size(14.)
                .color(MUTED),
            );
        });
    }
}
impl App {
    fn game_settings(&mut self, ui: &mut Ui) {
        if let Ok(exe) = std::env::current_exe() {
            group(ui, "In-game overlay");
            #[cfg(target_os = "linux")]
            note(
                ui,
                "Show two checkpoint goals on SteamOS. Exact offers need the optional observer.",
            );
            #[cfg(target_os = "macos")]
            note(
                ui,
                "Live offers include damage estimates. Checkpoint mode waits for a new save.",
            );
            note(
                ui,
                "Use this in Hades II launch options. Keep existing arguments.",
            );
            let cmd = format!("\"{}\" --play -- %command%", exe.display());
            #[cfg(target_os = "macos")]
            let cmd = if std::path::Path::new("/Applications/Buddy.app/Contents/MacOS/buddy")
                .is_file()
            {
                r#""/Applications/Buddy.app/Contents/MacOS/buddy" --bridge --game hades2 -- %command%"#.to_owned()
            } else {
                cmd
            };
            if self.settings.action(ui, "Copy launch command", "Steam  ›") {
                ui.ctx().copy_text(cmd.clone());
            }
            ui.add(
                Label::new(RichText::new(cmd).monospace().size(13.).color(MUTED))
                    .wrap()
                    .selectable(true),
            );
        }
        group(ui, "Checkpoint reader");
        ui.label(RichText::new(&self.status).color(IVORY));
        note(
            ui,
            match crate::icons::IMAGES.get() {
                Some(map) if !map.is_empty() => format!(
                    "{} icons from {}",
                    map.len(),
                    crate::icons::cache::SOURCE.get().unwrap_or(&"game files")
                ),
                Some(_) => "Using symbols · no readable game or private icon cache".into(),
                None => "Reading game artwork…".into(),
            },
        );
        if self.settings.action(
            ui,
            "Save locations",
            if self.settings.paths { "Hide" } else { "Show" },
        ) {
            self.settings.paths = !self.settings.paths;
        }
        let reveal = crate::paths::reveal_chaos();
        if self
            .settings
            .action(ui, "Reveal Chaos exits", if reveal { "On" } else { "Off" })
        {
            self.status = match crate::paths::set_reveal(!reveal) {
                Ok(()) => "Exit preference saved for the next game launch.".into(),
                Err(e) => format!("Could not save exit preference · {e}"),
            };
        }
        note(
            ui,
            "Revealed rewards can appear in shared recordings. Takes effect on next launch.",
        );
        if self.settings.paths {
            note(
                ui,
                "Buddy checks the latest local profile every two seconds. A saved choice may already be over.",
            );
            let paths = crate::paths::directories();
            if paths.is_empty() {
                note(ui, "No save folder found yet.");
            }
            for path in paths {
                ui.add(
                    Label::new(
                        RichText::new(path.display().to_string())
                            .size(14.)
                            .color(MUTED),
                    )
                    .wrap()
                    .selectable(true),
                );
            }
        }
    }
    pub(super) fn settings_page(&mut self, ui: &mut Ui) {
        let area = ui.available_rect_before_wrap();
        let bounds =
            Rect::from_center_size(area.center(), vec2(area.width().min(780.), area.height()));
        ui.scope_builder(UiBuilder::new().max_rect(bounds), |ui| {
            self.settings.begin(ui.ctx());
            self.settings.tabs(ui);
            let section = self.settings.section;
            ScrollArea::vertical()
                .id_salt(("settings", section))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    match section {
                        Section::General => self.settings.general(ui),
                        Section::Connections => self.connections.settings(
                            ui,
                            &mut self.settings,
                            self.editor.book.selected(),
                        ),
                        Section::Game => self.game_settings(ui),
                    }
                    self.settings.finish();
                    ui.add_space(8.);
                });
        });
    }
}
