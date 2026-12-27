mod art;
mod connections;
mod editor;
mod history;
mod pad;
mod planner;
#[cfg(target_os = "macos")]
mod vision;
use crate::{
    advisor::Kind,
    collector::Watch,
    model::{Night, Profile},
    plans::{self, PLANS},
};
use art::*;
use egui::*;
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

#[derive(Default, PartialEq, Clone, Copy)]
enum Tab {
    #[default]
    Builds,
    Editor,
    History,
    Settings,
}
type Update = Result<(u32, Profile), String>;
#[derive(Default)]
struct App {
    editor: editor::Editor,
    connections: connections::Connections,
    #[cfg(target_os = "macos")]
    vision: vision::Vision,
    tab: Tab,
    plan: usize,
    night: usize,
    screen: usize,
    held: Vec<String>,
    kind: Kind,
    choice: [String; 2],
    low: bool,
    budget: u32,
    costs: [u32; 2],
    origination: bool,
    slot: Option<u32>,
    profile: Profile,
    status: String,
    rx: Option<Receiver<Update>>,
    scroll: bool,
    query: String,
}
impl App {
    fn start(ctx: &Context) -> Self {
        let paint = ctx.clone();
        std::thread::spawn(move || {
            use crate::icons::*;
            if let Ok((catalog, images, source)) = cache::resolve() {
                let _ = CATALOG.set(catalog);
                let _ = cache::SOURCE.set(source);
                let _ = IMAGES.set(images);
            } else {
                let _ = IMAGES.set(Default::default());
            }
            paint.request_repaint();
        });
        let (tx, rx) = mpsc::sync_channel(2);
        let context = ctx.clone();
        std::thread::spawn(move || {
            let mut watcher = Watch::default();
            let mut last_error = None;
            loop {
                let next = match watcher.poll() {
                    Ok(Some(pair)) => {
                        last_error = None;
                        Some(Ok(pair))
                    }
                    Err(e) if last_error.as_ref() != Some(&e.to_string()) => {
                        last_error = Some(e.to_string());
                        Some(Err(e.to_string()))
                    }
                    _ => None,
                };
                if let Some(update) = next {
                    if tx.send(update).is_err() {
                        break;
                    }
                    context.request_repaint();
                }
                std::thread::sleep(Duration::from_secs(2));
            }
        });
        let mut s = Self {
            editor: editor::Editor::load(),
            rx: Some(rx),
            status: "Looking for a checkpoint…".into(),
            ..Default::default()
        };
        s.select(
            s.editor
                .book
                .selected()
                .and_then(|b| b.index())
                .unwrap_or(0),
        );
        s
    }
    fn select(&mut self, i: usize) {
        self.plan = i;
        self.held.clear();
        self.low = false;
        self.budget = 200;
        self.costs = [150, 125];
        self.origination = false;
        self.set_kind(Kind::Door)
    }
    fn nights(&self) -> impl Iterator<Item = &Night> {
        self.profile.current.iter().chain(&self.profile.history)
    }
    fn tick(&mut self) {
        while let Some(Ok(update)) = self.rx.as_ref().map(Receiver::try_recv) {
            match update {
                Ok((slot, p)) => {
                    let was = self.nights().nth(self.night).map(|n| n.number);
                    self.status = format!("Profile {slot}  ·  Revision {}", p.revision);
                    self.profile = p;
                    let found = self.nights().position(|n| Some(n.number) == was);
                    if self.slot != Some(slot)
                        || found.is_none()
                        || self.night == 0 && found != Some(0)
                    {
                        self.night = 0;
                        if !self.connections.remote() {
                            self.screen = 0;
                        }
                    } else {
                        self.night = found.unwrap_or_default()
                    }
                    self.slot = Some(slot);
                }
                Err(e) => self.status = e,
            }
        }
    }
    fn draw(&mut self, ctx: &Context) {
        self.tick();
        let scroll = std::mem::take(&mut self.scroll);
        if !ctx.wants_keyboard_input() {
            if ctx.input(|i| i.key_pressed(Key::Tab)) {
                self.tab = match self.tab {
                    Tab::Builds => Tab::History,
                    Tab::Editor => Tab::Builds,
                    Tab::History => Tab::Settings,
                    Tab::Settings => Tab::Builds,
                };
                self.scroll = true
            }
            let delta = ctx.input(|i| {
                i.key_pressed(Key::ArrowDown) as isize - i.key_pressed(Key::ArrowUp) as isize
            });
            if delta != 0
                && !Popup::is_any_open(ctx)
                && !(self.tab == Tab::History && self.connections.remote())
            {
                match self.tab {
                    Tab::Builds => self.move_plan(delta),
                    Tab::History => {
                        self.connections.local();
                        let len = self.nights().count();
                        self.night = self
                            .night
                            .saturating_add_signed(delta)
                            .min(len.saturating_sub(1));
                        self.screen = 0
                    }
                    Tab::Settings | Tab::Editor => (),
                }
                self.scroll = true;
            }
        }
        let small = ctx.content_rect().width() < 700.;
        let compact_header = ctx.content_rect().width() < 800.;
        TopBottomPanel::top("crown")
            .frame(
                Frame::new()
                    .fill(INK)
                    .inner_margin(Margin::symmetric(if small { 6 } else { 16 }, 9)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if !compact_header {
                        let (r, _) = ui.allocate_exact_size(vec2(34., 34.), Sense::hover());
                        moon(ui.painter(), r.center(), 14.);
                        ui.label(RichText::new("Hades II").font(heading(25.)).color(GOLD));
                        ui.add_space(16.);
                    }
                    ui.selectable_value(&mut self.tab, Tab::Builds, "Builds");
                    if self.tab == Tab::Editor {
                        ui.label(RichText::new("Editor").color(MINT));
                    }
                    ui.selectable_value(&mut self.tab, Tab::History, "Chronicle");
                    ui.selectable_value(&mut self.tab, Tab::Settings, "Settings");
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if buddy_plugin_api::window_mode(ctx) == Some(true)
                            && ui.button("Games").clicked()
                        {
                            buddy_plugin_api::open_games(ctx)
                        }
                        if !small {
                            self.connections.picker(ui, &mut self.tab, &mut self.screen);
                        }
                        if !small && !self.connections.remote() && ui.available_width() > 200. {
                            ui.add(
                                Label::new(RichText::new(&self.status).color(MUTED).size(14.))
                                    .truncate(),
                            );
                        }
                    });
                });
                if small {
                    ui.horizontal(|ui| {
                        ui.label("Device");
                        self.connections.picker(ui, &mut self.tab, &mut self.screen);
                    });
                }
            });
        let shelf =
            self.tab == Tab::Builds || (self.tab == Tab::History && !self.connections.remote());
        if shelf && !small {
            let width = (ctx.content_rect().width() * 0.247).clamp(198., 290.);
            SidePanel::left("shelf")
                .exact_width(width)
                .resizable(false)
                .frame(
                    Frame::new()
                        .fill(Color32::from_rgb(21, 20, 40))
                        .inner_margin(10.),
                )
                .show(ctx, |ui| {
                    self.shelf(ui, scroll);
                });
        }
        CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(INK)
                    .inner_margin(if small { 10. } else { 18. }),
            )
            .show(ctx, |ui| {
                if small && shelf {
                    ui.horizontal(|ui| {
                        let len = if self.tab == Tab::History {
                            self.nights().count()
                        } else {
                            self.visible().len()
                        };
                        let i = if self.tab == Tab::History {
                            self.night
                        } else {
                            self.visible()
                                .iter()
                                .position(|&i| i == self.current_row())
                                .unwrap_or(0)
                        };
                        let mut next = i;
                        if ui.button("‹ Prev").clicked() {
                            next = i.saturating_sub(1)
                        }
                        if ui.button("Next ›").clicked() {
                            next = (i + 1).min(len.saturating_sub(1))
                        }
                        if next != i {
                            if self.tab == Tab::History {
                                self.connections.local();
                                self.night = next;
                                self.screen = 0
                            } else {
                                self.move_plan(next as isize - i as isize)
                            }
                        }
                        if len > 0 {
                            ui.label(format!("{} / {}", next + 1, len));
                        }
                    });
                }
                ScrollArea::vertical()
                    .id_salt(("main", self.tab as u8, self.plan, self.night))
                    .auto_shrink([false, false])
                    .show(ui, |ui| match self.tab {
                        Tab::Builds => {
                            self.build_actions(ui);
                            if small {
                                ui.collapsing("Filter paths", |ui| self.filters(ui));
                            }
                            if !self.visible().is_empty() {
                                self.planner(ui)
                            }
                        }
                        Tab::Editor => self.studio(ui),
                        Tab::History => self.history(ui),
                        Tab::Settings => self.settings(ui),
                    });
            });
    }
    fn shelf(&mut self, ui: &mut Ui, scroll: bool) {
        let history = self.tab == Tab::History;
        let n = if history {
            self.nights().count()
        } else {
            self.filters(ui);
            self.editor.count()
        };
        ui.add_space(5.);
        ui.label(
            RichText::new(if history {
                format!("{n} local nights")
            } else {
                format!("{} build paths", self.visible().len())
            })
            .font(heading(20.))
            .color(GOLD),
        );
        line(ui);
        if history {
            ui.add(
                TextEdit::singleline(&mut self.query)
                    .hint_text("Weapon, Aspect, result…")
                    .desired_width(f32::INFINITY),
            );
        }
        let query = self.query.trim().to_lowercase();
        let mut next = None;
        ScrollArea::vertical()
            .id_salt(("shelf", history))
            .show(ui, |ui| {
                for i in 0..n {
                    let (title, details, active) = if history {
                        let Some(n) = self.nights().nth(i) else {
                            continue;
                        };
                        let title = format!("#{}   {}", n.number, plans::aspect(&n.aspect));
                        let desc = format!("{} · {}", plans::weapon(&n.weapon), n.outcome);
                        if !format!("{title} {desc} {}", n.route)
                            .to_lowercase()
                            .contains(&query)
                        {
                            continue;
                        }
                        (title, desc, i == self.night)
                    } else {
                        if !self.editor.matches(i) {
                            continue;
                        }
                        let (idx, b) = self.editor.entry(i);
                        let p = &PLANS[idx];
                        (
                            b.map_or_else(|| p.name.to_owned(), |b| b.name.clone()),
                            format!("{} · {}", plans::weapon(p.weapon), plans::aspect(p.aspect)),
                            i == self.current_row(),
                        )
                    };
                    let (r, response) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 51.), Sense::click());
                    if response.clicked() {
                        next = Some(i)
                    }
                    if (scroll || self.scroll) && active {
                        response.scroll_to_me(Some(Align::Center))
                    }
                    if ui.is_rect_visible(r) {
                        let p = ui.painter();
                        if active || response.hovered() {
                            p.rect_filled(r, 5., if active { JADE } else { PANEL });
                        }
                        diamond(
                            p,
                            r.left_center() + vec2(12., 0.),
                            7.,
                            if active { MINT } else { LINE },
                            active,
                        );
                        let x = r.left() + 26.;
                        p.text(
                            pos2(x, r.top() + 4.),
                            Align2::LEFT_TOP,
                            title,
                            bold(if r.width() < 218. { 15. } else { 17. }),
                            if active { MINT } else { IVORY },
                        );
                        p.text(
                            pos2(x, r.bottom() - 5.),
                            Align2::LEFT_BOTTOM,
                            details,
                            FontId::proportional(if r.width() < 218. { 12. } else { 14. }),
                            MUTED,
                        );
                    }
                }
            });
        if let Some(i) = next {
            if history {
                self.connections.local();
                self.night = i;
                self.screen = 0
            } else {
                self.choose(i)
            }
        }
    }
    fn settings(&mut self, ui: &mut Ui) {
        ui.label(RichText::new("Hades II").font(heading(30.)).color(GOLD));
        ui.label(format!(
            "Test version {}   ·   Buddy SDK 0.2.0",
            env!("CARGO_PKG_VERSION")
        ));
        line(ui);
        if let Some(mut g) = buddy_plugin_api::general(ui.ctx()) {
            ui.horizontal(|ui| {
                ui.label("Buddy scale");
                if ui.button("−").clicked() {
                    g.scale_step = (g.scale_step - 1).max(-2);
                    buddy_plugin_api::update_general(ui.ctx(), g)
                }
                ui.label(format!("{}%", g.percent()));
                if ui.button("+").clicked() {
                    g.scale_step = (g.scale_step + 1).min(4);
                    buddy_plugin_api::update_general(ui.ctx(), g)
                }
            });
            if ui
                .checkbox(&mut g.prerelease, "Include Buddy prereleases")
                .changed()
            {
                buddy_plugin_api::update_general(ui.ctx(), g)
            }
        }
        self.connections.settings(ui, self.editor.book.selected());
        #[cfg(target_os = "linux")]
        if let Ok(exe) = std::env::current_exe() {
            ui.label(
                RichText::new("SteamOS overlay")
                    .font(heading(21.))
                    .color(GOLD),
            );
            ui.label("Use this command in Hades II launch options to follow your next two targets. Keep existing options. Exact offers need the optional observer.");
            let cmd = format!("\"{}\" --play -- %command%", exe.display());
            ui.label(&cmd);
            if ui.button("Copy launch command").clicked() {
                ui.ctx().copy_text(cmd);
            }
        }
        #[cfg(target_os = "macos")]
        self.overlay(ui);
        ui.add_space(12.);
        ui.label(
            RichText::new("Checkpoint reader")
                .font(heading(22.))
                .color(MINT),
        );
        ui.label(&self.status);
        ui.label(match crate::icons::IMAGES.get() {
            Some(map) if !map.is_empty() => format!(
                "{} icons from {}",
                map.len(),
                crate::icons::cache::SOURCE.get().unwrap_or(&"game files")
            ),
            Some(_) => "Using symbols · no readable game or private icon cache".into(),
            None => "Reading game artwork…".into(),
        });
        for d in crate::paths::directories() {
            ui.label(RichText::new(d.display().to_string()).color(MUTED));
        }
        ui.label("Checks the newest local profile every two seconds. A saved choice may already be over. No game files are modified.");
        ui.add_space(12.);
        ui.label(RichText::new("Controls").font(heading(22.)).color(GOLD));
        ui.label("Tab changes pages. Up and Down browse builds or nights. Use the D-pad to focus, left stick to point, right stick to scroll, bumpers for pages and triggers for paths or gods. X opens the controller keyboard in a text field.");
    }
}
pub fn serve() -> std::io::Result<()> {
    let ctx = Context::default();
    setup(&ctx);
    let _recorder = crate::peers::background();
    let mut app = App::start(&ctx);
    let pad = std::cell::RefCell::new(pad::Pad::start());
    buddy_plugin_api::run_with_input(
        &ctx,
        std::io::stdin().lock(),
        std::io::stdout().lock(),
        |ctx, raw| pad.borrow_mut().poll(ctx, raw),
        |ctx| {
            let mut p = pad.borrow_mut();
            app.controls(ctx, &mut p);
            app.draw(ctx);
            p.paint(ctx);
        },
    )
}
