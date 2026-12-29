//! Same optional SDL and GameController readers as the Ravenswatch plugin.
use super::{App, Tab, art::*};
use egui::*;
use std::time::Duration;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
use macos::Controller;
#[cfg(not(target_os = "macos"))]
mod sdl;
#[cfg(not(target_os = "macos"))]
use sdl::Controller;
#[derive(Clone, Copy, Default)]
enum Device {
    #[default]
    Xbox,
    PlayStation,
    DualSense,
    Switch,
}
#[derive(Default)]
struct Sample {
    keys: [bool; 15],
    x: i16,
    y: i16,
    right_y: i16,
    triggers: [i16; 2],
    family: Device,
}
#[derive(Default)]
pub(super) struct Pad {
    controller: Option<Controller>,
    last: Sample,
    point: Option<Pos2>,
    mouse_down: bool,
    focus: Option<FocusDirection>,
    page: isize,
    step: isize,
    keyboard: Option<usize>,
    back: bool,
    add: bool,
    analyze: bool,
    filter: bool,
    connected: bool,
}
const KEYS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 -⌫✓";
fn key(input: &mut RawInput, key: Key) {
    for pressed in [true, false] {
        input.events.push(Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        });
    }
}
impl Pad {
    pub fn start() -> Self {
        Self {
            controller: Controller::new(),
            ..Default::default()
        }
    }
    pub fn poll(&mut self, ctx: &Context, input: &mut RawInput) {
        let sample = self.controller.as_mut().and_then(Controller::sample);
        self.connected = sample.is_some();
        if !self.connected {
            self.point = None;
            self.keyboard = None;
        }
        self.process(input, sample.unwrap_or_default());
        if self.connected && input.focused {
            ctx.request_repaint_after(Duration::from_millis(16));
        }
    }
    fn process(&mut self, input: &mut RawInput, s: Sample) {
        let old = std::mem::replace(&mut self.last, s);
        let s = &self.last;
        let edge = |i: usize| s.keys[i] && !old.keys[i];
        let rect = input
            .screen_rect
            .unwrap_or_else(|| Rect::from_min_size(Pos2::ZERO, vec2(720., 412.)));
        if !input.focused {
            self.keyboard = None;
            self.point = None;
            self.mouse_down = false;
            return;
        }
        if edge(2) {
            self.keyboard = if self.keyboard.is_some() {
                None
            } else {
                Some(0)
            };
        }
        let dx = edge(14) as isize - edge(13) as isize;
        let dy = edge(12) as isize - edge(11) as isize;
        if let Some(i) = self.keyboard {
            let pos = (i as isize + dx + 10 * dy).rem_euclid(40) as usize;
            self.keyboard = Some(pos);
            if edge(1) {
                self.keyboard = None;
            } else if edge(3) {
                key(input, Key::Backspace)
            } else if edge(0) {
                match KEYS.chars().nth(pos).unwrap() {
                    '✓' => self.keyboard = None,
                    '⌫' => key(input, Key::Backspace),
                    c => input.events.push(Event::Text(c.to_string())),
                }
            }
            return;
        }
        if edge(1) {
            key(input, Key::Escape);
            self.back = true
        }
        self.analyze = edge(7);
        self.filter = edge(8);
        if edge(3) {
            self.add = true;
        }
        self.page = edge(10) as isize - edge(9) as isize;
        self.step = (s.triggers[1] > 16000 && old.triggers[1] <= 16000) as isize
            - (s.triggers[0] > 16000 && old.triggers[0] <= 16000) as isize;
        if dx != 0 || dy != 0 {
            self.focus = Some(match (dx, dy) {
                (1, _) => FocusDirection::Right,
                (-1, _) => FocusDirection::Left,
                (_, 1) => FocusDirection::Down,
                _ => FocusDirection::Up,
            });
            if !self.mouse_down {
                self.point = None;
                input.events.push(Event::PointerGone);
            }
        }
        let axis = |v: i16| {
            if v.unsigned_abs() > 7200 {
                v as f32 / 32768.
            } else {
                0.
            }
        };
        let delta = vec2(axis(s.x), axis(s.y)) * input.predicted_dt.clamp(0.01, 0.05) * 820.;
        let scroll = -axis(s.right_y) * 18.;
        if delta != Vec2::ZERO || scroll != 0. {
            let point = rect
                .shrink(2.)
                .clamp(self.point.unwrap_or(rect.center()) + delta);
            self.point = Some(point);
            input.events.push(Event::PointerMoved(point));
            if scroll != 0. {
                input.events.push(Event::MouseWheel {
                    unit: MouseWheelUnit::Point,
                    delta: vec2(0., scroll),
                    modifiers: Modifiers::NONE,
                });
            }
        } else if input
            .events
            .iter()
            .any(|e| matches!(e, Event::PointerMoved(_)))
            && !self.mouse_down
        {
            self.point = None;
        }
        if let Some(pos) = self.point {
            if edge(0) || self.mouse_down && !s.keys[0] {
                self.mouse_down = s.keys[0];
                input.events.push(Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed: self.mouse_down,
                    modifiers: Modifiers::NONE,
                });
            }
        } else if edge(0) {
            key(input, Key::Enter)
        }
    }
    pub fn paint(&mut self, ctx: &Context) {
        if !self.connected {
            return;
        }
        ctx.request_repaint_after(Duration::from_millis(16));
        if let Some(dir) = self.focus.take() {
            ctx.memory_mut(|m| {
                m.move_focus(if m.focused().is_some() {
                    dir
                } else {
                    FocusDirection::Next
                })
            });
        }
        let p = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::new("pad")));
        if let Some(i) = self.keyboard {
            let area = ctx.content_rect();
            let unit = (area.width() / 11.).min(40.);
            let r = Rect::from_center_size(area.center(), vec2(unit * 10., unit * 4.));
            p.rect_filled(r.expand(6.), 6., PANEL);
            for (j, c) in KEYS.chars().enumerate() {
                let cell = Rect::from_min_size(
                    r.min + vec2((j % 10) as f32, (j / 10) as f32) * unit,
                    Vec2::splat(unit),
                );
                p.rect_filled(cell.shrink(1.), 3., if i == j { MINT } else { INK });
                p.text(
                    cell.center(),
                    Align2::CENTER_CENTER,
                    if c == ' ' { '␣' } else { c },
                    bold(17.),
                    if i == j { INK } else { IVORY },
                );
            }
        } else if let Some(pos) = self.point {
            p.circle_filled(pos, 7., INK);
            p.circle_stroke(pos, 7., Stroke::new(2_f32, MINT));
            p.circle_filled(pos, 2., IVORY);
        } else if let Some(r) = ctx
            .memory(|m| m.focused())
            .and_then(|id| ctx.read_response(id))
        {
            p.rect_stroke(
                r.rect.expand(2.),
                5.,
                Stroke::new(2_f32, MINT),
                StrokeKind::Outside,
            );
            if self.last.keys[11..].iter().any(|k| *k) {
                r.scroll_to_me(None);
            }
        }
    }
}
impl App {
    pub fn controls(&mut self, ctx: &Context, pad: &mut Pad) {
        if pad.connected {
            let names = match pad.last.family {
                Device::Xbox => "A select   B back   X type   Y new",
                Device::PlayStation | Device::DualSense => {
                    "Cross select   Circle back   Square type   Triangle new"
                }
                Device::Switch => "B select   A back   Y type   X new",
            };
            TopBottomPanel::bottom("controller").show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if self.tab == Tab::History && self.connections.recording_selected() {
                        let mark = names
                            .rsplit("   ")
                            .next()
                            .unwrap_or("")
                            .split_whitespace()
                            .next()
                            .unwrap_or("");
                        let (vertical,back)=if self.connections.analyze {("rooms","close")} else {("offers","follow")};
                        ui.colored_label(MINT, format!("{mark} mark   L3 analysis   R3 {}",self.connections.view_label()));
                        ui.label(format!("← → events   ↑ ↓ {vertical}   Triggers runs   Back {back}   Bumpers pages"));
                    } else if self.tab==Tab::Editor{
                        let save=match pad.last.family{Device::Xbox=>"Y",Device::Switch=>"X",_=>"Triangle"};
                        ui.colored_label(MINT,format!("{save} go to Save   L3 goals"));
                        ui.label("Triggers gods   Bumpers reorder   Sticks point / scroll");
                    } else if self.tab == Tab::Settings {
                        ui.colored_label(MINT, names.rsplit_once("   ").map_or(names, |s| s.0));
                        ui.label("D-pad · move / adjust    Triggers · sections    Bumpers · pages");
                    } else {
                        ui.colored_label(MINT, names);
                        ui.label("Bumpers · pages    Triggers · browse    Sticks · point / scroll");
                    }
                });
            });
        }
        if self.tab == Tab::History && self.connections.drawer && pad.back {
            self.connections.drawer = false;
            pad.back = false;
        }
        if self.tab == Tab::History
            && self.connections.recording_selected()
            && !Popup::is_any_open(ctx)
        {
            if std::mem::take(&mut pad.analyze) {
                self.connections.analyze ^= true;
            }
            if std::mem::take(&mut pad.filter) {
                self.connections.cycle_view();
            }
            match pad.focus.take() {
                Some(FocusDirection::Up) if self.connections.analyze => {
                    self.connections.step_room(-1, &mut self.screen)
                }
                Some(FocusDirection::Down) if self.connections.analyze => {
                    self.connections.step_room(1, &mut self.screen)
                }
                Some(FocusDirection::Up) => self.connections.step_offer(-1, &mut self.screen),
                Some(FocusDirection::Down) => self.connections.step_offer(1, &mut self.screen),
                Some(FocusDirection::Left) => self.connections.step_event(-1, &mut self.screen),
                Some(FocusDirection::Right) => self.connections.step_event(1, &mut self.screen),
                _ => (),
            }
            if pad.back {
                if self.connections.analyze {
                    self.connections.analyze = false;
                } else {
                    self.connections.follow(&mut self.screen);
                }
            }
            if pad.add {
                self.connections.mark();
            }
        }
        if self.tab == Tab::Editor && !Popup::is_any_open(ctx) {
            if std::mem::take(&mut pad.analyze) {
                self.editor.focus_goal = true;
            }
            if std::mem::take(&mut pad.add) {
                self.editor.focus_save = true;
            }
            self.editor.shift = std::mem::take(&mut pad.page);
        }
        if pad.back {
            pad.back = false;
            if !Popup::is_any_open(ctx)
                && (self.tab == Tab::Settings
                    || self.tab == Tab::Editor && !ctx.wants_keyboard_input())
            {
                ctx.memory_mut(|m| m.stop_text_input());
                self.tab = Tab::Builds;
            }
        }
        if pad.add {
            pad.add = false;
            if self.tab == Tab::Builds {
                self.new_build(false);
                self.editor.focus_catalog = true;
            }
        }
        let page = std::mem::take(&mut pad.page);
        if page != 0 {
            ctx.memory_mut(|m| m.stop_text_input());
            let tabs = [Tab::Builds, Tab::History, Tab::Settings];
            let i = tabs.iter().position(|t| *t == self.tab).unwrap_or(0);
            self.tab = tabs[(i as isize + page).rem_euclid(3) as usize];
        }
        if self.tab == Tab::Settings && !Popup::is_any_open(ctx) {
            self.settings.direction = pad.focus.take();
        }
        let step = std::mem::take(&mut pad.step);
        if step != 0 && !Popup::is_any_open(ctx) {
            match self.tab {
                Tab::Builds => self.move_plan(step),
                Tab::History => self.connections.step_night(
                    step,
                    &self.profile,
                    &mut self.night,
                    &mut self.screen,
                ),
                Tab::Editor => {
                    self.editor.focus_catalog = true;
                    self.editor.deity = (self.editor.deity as isize + step)
                        .rem_euclid((crate::icons::GODS.len() + 1) as isize)
                        as usize
                }
                Tab::Settings => self.settings.cycle(ctx, step),
            }
            self.scroll = true;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bumpers_reach_builds_and_settings_from_run_history() {
        let ctx = Context::default();
        setup(&ctx);
        let mut app = App::default();
        let mut pad = Pad::default();
        assert!(app.tab == Tab::History && app.connections.recording_selected());
        for (page, expected) in [(-1, Tab::Builds), (1, Tab::History), (1, Tab::Settings)] {
            pad.page = page;
            let _ = ctx.run(RawInput::default(), |ctx| app.controls(ctx, &mut pad));
            assert!(app.tab == expected);
        }
    }

    #[test]
    fn history_stick_clicks_filter_and_back_exits_analysis_first() {
        let ctx = Context::default();
        let mut app = App::default();
        let mut pad = Pad::default();
        let mut input = RawInput::default();
        for button in [7, 8, 1] {
            let mut s = Sample::default();
            s.keys[button] = true;
            pad.process(&mut input, s);
            let _ = ctx.run(std::mem::take(&mut input), |ctx| {
                app.controls(ctx, &mut pad)
            });
            assert_eq!(app.connections.analyze, button != 1);
        }
        assert_eq!(app.connections.view_label(), "Offers");
    }
    #[test]
    fn editor_pad_add_reorder_and_reach_save_without_writing() {
        for (w, h) in [(720., 412.), (1280., 800.)] {
            let ctx = Context::default();
            setup(&ctx);
            let mut app = App {
                tab: Tab::Builds,
                ..Default::default()
            };
            let mut pad = Pad {
                connected: true,
                ..Default::default()
            };
            let mut press = |key: usize| {
                for down in [true, false] {
                    let mut sample = Sample::default();
                    if key == 15 {
                        sample.triggers[1] = if down { i16::MAX } else { 0 };
                    } else {
                        sample.keys[key] = down;
                    }
                    let mut raw = RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(w, h))),
                        ..Default::default()
                    };
                    pad.process(&mut raw, sample);
                    let _ = ctx.run(raw, |ctx| {
                        app.controls(ctx, &mut pad);
                        app.draw(ctx);
                        pad.paint(ctx);
                    });
                }
                assert!(app.tab == Tab::Editor);
                app.editor.draft.as_ref().unwrap().boons.clone()
            };
            assert!(press(3).is_empty());
            let first = press(0);
            assert_eq!(first.len(), 1);
            press(15);
            press(12);
            let second = press(0);
            assert_eq!(second.len(), 2);
            let goals = press(7);
            assert_eq!(goals.len(), 2);
            let reversed = press(10);
            assert_eq!(reversed[1], goals[0]);
            assert_eq!(press(3), reversed);
            assert!(app.editor.book.builds.is_empty());
        }
    }
    #[test]
    fn settings_browse_adjust_and_restore_focus() {
        use buddy_plugin_api::General;
        for (w, h) in [(480., 320.), (720., 412.), (1180., 800.)] {
            let ctx = Context::default();
            setup(&ctx);
            let mut app = App {
                tab: Tab::Settings,
                ..Default::default()
            };
            let mut pad = Pad {
                connected: true,
                ..Default::default()
            };
            let mut prefs = General::default();
            let mut frame = |sample| {
                ctx.data_mut(|d| d.insert_temp(Id::new("buddy.general"), prefs));
                let mut raw = RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(w, h))),
                    ..Default::default()
                };
                pad.process(&mut raw, sample);
                let out = ctx.run(raw, |ctx| {
                    app.controls(ctx, &mut pad);
                    CentralPanel::default().show(ctx, |ui| app.settings_page(ui));
                    pad.paint(ctx);
                });
                let change =
                    ctx.data_mut(|d| d.remove_temp::<General>(Id::new("buddy.general.change")));
                if let Some(value) = change {
                    prefs = value;
                }
                let visible = out
                    .shapes
                    .iter()
                    .filter_map(|s| match &s.shape {
                        Shape::Text(t) if s.clip_rect.contains(t.pos + t.galley.size() * 0.5) => {
                            Some(t.galley.text().to_owned())
                        }
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                (change, visible)
            };
            let press = |key: usize| {
                let mut s = Sample::default();
                s.keys[key] = true;
                s
            };
            let trigger = |side: usize| {
                let mut s = Sample::default();
                s.triggers[side] = i16::MAX;
                s
            };
            assert_eq!(frame(Sample::default()).0, None);
            assert_eq!(frame(press(14)).0.unwrap().scale_step, 1);
            assert_eq!(frame(press(14)).0, None);
            assert_eq!(frame(press(12)).0, None);
            assert_eq!(frame(trigger(0)).0, None);
            let game = frame(Sample::default()).1;
            let heading = if cfg!(target_os = "linux") {
                "In-game overlay"
            } else {
                "Checkpoint reader"
            };
            assert!(game.iter().any(|t| t == heading));
            assert_eq!(frame(trigger(1)).0, None);
            assert!(frame(press(0)).0.unwrap().prerelease);
            assert_eq!(frame(press(0)).0, None);
            assert_eq!(frame(press(12)).0, None);
            frame(Sample::default());
            assert_eq!(frame(press(0)).0, None);
            let mut labels = Vec::new();
            for _ in 0..24 {
                labels = frame(Sample::default()).1;
            }
            assert!(
                labels.iter().any(|t| t == "Hide"),
                "guide out of view at {w}"
            );
            frame(press(1));
            assert!(app.tab == Tab::Builds);
        }
    }

    #[test]
    fn controller_edges_and_typing() {
        let mut p = Pad::default();
        let mut i = RawInput::default();
        let press = |k: usize| {
            let mut s = Sample::default();
            s.keys[k] = true;
            s
        };
        p.process(&mut i, press(2));
        p.process(&mut i, press(0));
        p.process(&mut i, press(0));
        assert_eq!(
            i.events
                .iter()
                .filter(|v| matches!(v,Event::Text(text) if text=="A"))
                .count(),
            1
        );
        p.process(&mut i, press(1));
        assert!(p.keyboard.is_none());
        p.process(&mut i, press(10));
        assert_eq!(p.page, 1);
        i.focused = false;
        p.process(&mut i, press(3));
        assert!(!p.add);
    }
}
