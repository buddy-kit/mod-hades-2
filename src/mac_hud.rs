//! Passive native Space overlay. Geometry comes from the window server.
use crate::{
    advisor::{self, Decision, apply},
    builds,
    collector::Feed,
    icons,
    model::{Night, Offer, Screen},
    peers,
    plans::{PLANS, label},
    ui::art::*,
};
use anyhow::Result;
use egui::*;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSApplication, NSWindowCollectionBehavior as Behavior, NSWorkspace};
use objc2_core_foundation::{
    CFArray, CFDictionary, CFNumber, CFRetained, CFString, CFType, CGRect,
};
use objc2_core_graphics::{
    CGRectMakeWithDictionaryRepresentation, CGWindowListCopyWindowInfo, CGWindowListOption,
    kCGNullWindowID, kCGWindowBounds, kCGWindowLayer, kCGWindowOwnerPID,
};
use std::{
    process::{Child, ExitStatus},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS};
type Window = CFDictionary<CFString, CFType>;
fn number(window: &Window, key: &CFString) -> Option<i32> {
    window.get(key)?.downcast_ref::<CFNumber>()?.as_i32()
}

fn bounds(window: &Window) -> Option<Rect> {
    // SAFETY: this immutable dictionary key is exported by CoreGraphics.
    let value = window.get(unsafe { kCGWindowBounds })?;
    let dict = value.downcast_ref::<CFDictionary>()?;
    let mut rect = CGRect::default();
    // SAFETY: the window server supplies a CGRect dictionary and out points to
    // a valid local CGRect. Only a successful conversion is used.
    if !unsafe { CGRectMakeWithDictionaryRepresentation(Some(dict), &mut rect) } {
        return None;
    }
    // Quartz screen coordinates are already global, top-left-origin points,
    // including on Retina and on displays above/to the left of the primary.
    let rect = Rect::from_min_size(
        egui::pos2(rect.origin.x as f32, rect.origin.y as f32),
        egui::vec2(rect.size.width as f32, rect.size.height as f32),
    );
    (rect.is_finite() && rect.is_positive()).then_some(rect)
}

fn visible_game(pid: i32) -> Option<Rect> {
    let entries = CGWindowListCopyWindowInfo(
        CGWindowListOption::OptionOnScreenOnly | CGWindowListOption::ExcludeDesktopElements,
        kCGNullWindowID,
    )?;
    // SAFETY: CoreGraphics specifies an array of window dictionaries with
    // CFString keys and CoreFoundation values, ordered from front to back.
    let entries = unsafe { CFRetained::cast_unchecked::<CFArray<Window>>(entries) };
    // SAFETY: these immutable string constants are exported by CoreGraphics.
    let (owner, layer) = unsafe { (kCGWindowOwnerPID, kCGWindowLayer) };
    entries
        .iter()
        .filter(|w| number(w, owner) == Some(pid) && number(w, layer) == Some(0))
        .filter_map(|w| bounds(&w))
        .max_by(|a, b| a.area().total_cmp(&b.area()))
}

const SIZE: [f32; 2] = [324., 474.];

pub fn wait(mut child: Child, data: Feed, native: bool) -> Result<ExitStatus> {
    if std::env::var_os("HADES2_HEADLESS").is_some() {
        return Ok(child.wait()?);
    }
    let child = Arc::new(Mutex::new(child));
    if let Err(e) = run(Some(child.clone()), data, native) {
        eprintln!("HUD unavailable: {e}");
    }
    Ok(child.lock().unwrap().wait()?)
}

pub fn preview() -> Result<()> {
    let data = Feed::default();
    if let Ok(Some((slot, p))) = crate::collector::Watch::default().poll() {
        data.lock().unwrap().observe(slot, p.current, true);
    }
    run(None, data, false)
}

type Game = Arc<Mutex<Child>>;
fn run(game: Option<Game>, data: Feed, native: bool) -> Result<()> {
    let opts = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        event_loop_builder: Some(Box::new(|builder| {
            builder
                .with_activation_policy(ActivationPolicy::Accessory)
                .with_activate_ignoring_other_apps(false);
        })),
        viewport: ViewportBuilder::default()
            .with_inner_size(SIZE)
            .with_active(false)
            .with_taskbar(false)
            .with_transparent(true)
            .with_always_on_top()
            .with_mouse_passthrough(true)
            .with_decorations(false)
            .with_resizable(false),
        persist_window: false,
        ..Default::default()
    };
    eframe::run_native(
        "Hades II Buddy",
        opts,
        Box::new(move |cc| {
            setup(&cc.egui_ctx);
            let app = NSApplication::sharedApplication(MainThreadMarker::new().unwrap());
            for win in app.windows().iter() {
                win.setCollectionBehavior(
                    Behavior::CanJoinAllSpaces
                        | Behavior::FullScreenAuxiliary
                        | Behavior::IgnoresCycle,
                );
                win.setLevel(25);
                win.setIgnoresMouseEvents(true);
            }
            std::thread::spawn(move || {
                if let Ok((catalog, images, _)) = icons::cache::resolve() {
                    let _ = icons::CATALOG.set(catalog);
                    let _ = icons::IMAGES.set(images);
                }
            });
            Ok(Box::new(Hud {
                game,
                native,
                data,
                start: Instant::now(),
                position: None,
                build: None,
                refresh: None,
            }))
        }),
    )
    .map_err(|e| anyhow::anyhow!("{e}"))
}

struct Hud {
    native: bool,
    game: Option<Game>,
    data: Feed,
    start: Instant,
    position: Option<Pos2>,
    build: Option<builds::Build>,
    refresh: Option<Instant>,
}
impl eframe::App for Hud {
    fn clear_color(&self, _: &Visuals) -> [f32; 4] {
        [0.; 4]
    }
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        ctx.request_repaint_after(Duration::from_millis(180));
        let preview = self.game.is_none();
        let pos = if let Some(game) = &self.game {
            let mut child = game.lock().unwrap();
            if !matches!(child.try_wait(), Ok(None)) {
                ctx.send_viewport_cmd(ViewportCommand::Close);
                return;
            }
            let pid = child.id() as i32;
            let front = NSWorkspace::sharedWorkspace().frontmostApplication();
            if !front.is_some_and(|a| a.processIdentifier() == pid && !a.isHidden()) {
                return;
            }
            let Some(rect) = visible_game(pid) else {
                return;
            };
            pos2(
                (rect.right() - SIZE[0] - 18.).max(rect.left()),
                rect.top() + rect.height() * 0.13,
            )
        } else {
            if self.start.elapsed() >= Duration::from_secs(8) {
                ctx.send_viewport_cmd(ViewportCommand::Close);
                return;
            }
            pos2(45., 80.)
        };
        if self.position != Some(pos) {
            ctx.send_viewport_cmd(ViewportCommand::OuterPosition(pos));
            eprintln!("Hades II Buddy · Glow HUD at {pos:?}");
            self.position = Some(pos);
        }
        if self
            .refresh
            .is_none_or(|t| t.elapsed() > Duration::from_secs(2))
        {
            self.build = peers::overlay();
            self.refresh = Some(Instant::now());
        }
        let data = self.data.lock().unwrap();
        let visible = data.hud(self.native);
        if !preview && visible.is_none() {
            return;
        }
        let review = data
            .review
            .is_some_and(|t| t.elapsed() < Duration::from_secs(16));
        Area::new("Bridge".into())
            .fixed_pos(Pos2::ZERO)
            .interactable(false)
            .show(ctx, |ui| {
                Frame::new()
                    .fill(INK.gamma_multiply(0.96))
                    .stroke(Stroke::new(1_f32, GOLD))
                    .corner_radius(10.)
                    .inner_margin(13.)
                    .show(ui, |ui| {
                        ui.set_width(SIZE[0] - 32.);
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(22.), Sense::hover());
                            moon(ui.painter(), r.center(), 10.);
                            ui.label(
                                RichText::new(if preview {
                                    "Buddy  /  Preview"
                                } else {
                                    "Hades II  /  Buddy"
                                })
                                .font(heading(21.))
                                .color(GOLD),
                            );
                        });
                        line(ui);
                        if preview
                            && let Some(n) = &data.night
                            && let Some(s) = n.screens.last()
                        {
                            ui.label(RichText::new("Last recorded choice").color(GOLD));
                            choices(ui, n, s, self.build.as_ref());
                        } else if preview {
                            ui.label(RichText::new("Sample choices").color(GOLD));
                            let s = Screen {
                                giver: "HestiaUpgrade".into(),
                                room: None,
                                options: [
                                    "HestiaWeaponBoon",
                                    "HestiaSpecialBoon",
                                    "HestiaCastBoon",
                                ]
                                .map(Offer::new)
                                .to_vec(),
                            };
                            let n = Night {
                                aspect: "DaggerHomingThrowAspect".into(),
                                ..Default::default()
                            };
                            choices(ui, &n, &s, None);
                        } else if self.native
                            && let Some(n) = visible
                        {
                            ui.label(
                                RichText::new(format!(
                                    "Live   ·   Night {}   ·   Room {}",
                                    n.number,
                                    n.depth.unwrap_or_default()
                                ))
                                .color(MINT),
                            );
                            if let Some(p) = n.live.as_ref().and_then(|v| v.prompt.as_ref()) {
                                pending(ui, p);
                            } else {
                                goals(ui, n, self.build.as_ref());
                            }
                        } else if let Some(n) = visible {
                            ui.label(
                                RichText::new(format!("Night {}   ·   Checkpoint", n.number))
                                    .color(MUTED),
                            );
                            if review && let Some(s) = n.screens.last() {
                                ui.label(RichText::new("Last recorded choice").color(GOLD));
                                choices(ui, n, s, self.build.as_ref());
                            } else {
                                goals(ui, n, self.build.as_ref());
                            }
                        }
                    });
            });
    }
}
fn goals(ui: &mut Ui, n: &Night, build: Option<&builds::Build>) {
    let Some(plan) = PLANS.iter().find(|p| p.aspect == n.aspect) else {
        ui.label("Waiting for a known Aspect");
        return;
    };
    builds::run(plan, build, |p| {
        ui.label(RichText::new(p.name).font(heading(19.)).color(MINT));
        if let (Some([hp, max]), Some([left, total])) = (n.health, n.defiance) {
            ui.label(
                RichText::new(format!(
                    "HP {hp}/{max}    ·    Death Defiance {left}/{total}"
                ))
                .size(15.)
                .color(if left == 0 || hp <= max / 3 {
                    GOLD
                } else {
                    IVORY
                }),
            );
        }
        if let Some(c) = &n.combat
            && c.total() > 0.
        {
            let taken = c
                .damage()
                .map(|v| format!("  ·  {v:.0} taken"))
                .unwrap_or_default();
            ui.label(
                RichText::new(format!("{:.0} dealt{taken}", c.total()))
                    .size(14.)
                    .color(MUTED),
            );
        }
        if let Some(g) = &n.reward {
            ui.label(format!("Room reward  ·  {g}"));
        } else if let Some(pool) = &n.next_pool {
            ui.label(format!("Next pool  ·  {pool}"));
        }
        if !n.exits.is_empty() {
            ui.label(
                RichText::new(format!("Saved exits (partial)  ·  {}", n.exits.join(", ")))
                    .color(GOLD),
            );
        }
        let pending = advisor::targets(n, p);
        if pending.is_empty() {
            ui.label("No open build targets");
        }
        for (i, id) in pending.iter().enumerate() {
            let detail = if n.reward.as_deref() == Some("Daedalus Hammer") {
                [
                    "First priority if offered",
                    "Second priority if offered",
                    "Third priority if offered",
                ][i]
            } else if n
                .reward
                .as_deref()
                .is_some_and(|g| crate::plans::god(id) == Some(g))
            {
                "If offered"
            } else if i == 0 {
                "Next target"
            } else {
                "Then"
            };
            row(ui, id, detail, i == 0);
        }
        if let Some(pick) = n
            .live
            .as_ref()
            .map(|s| &s.last_pick)
            .filter(|s| !s.is_empty())
        {
            line(ui);
            row(ui, pick, "Last pick", false);
        } else if let Some(pick) = n.screens.last().and_then(Screen::pick) {
            line(ui);
            row(ui, &pick.id, "Last recorded pick", false);
        }
    })
}
fn pending(ui: &mut Ui, p: &crate::live::Prompt) {
    ui.label(RichText::new(p.title()).font(heading(20.)).color(GOLD));
    let d = &p.decision;
    let mut info = vec![p.build.clone()];
    if let Some(g) = d.gold {
        info.push(format!("{g} gold"));
    }
    if let Some((r, c)) = p.reroll {
        info.push(format!("Reroll {c}/{r}"));
    }
    ui.label(RichText::new(info.join("  ·  ")).size(15.).color(MUTED));
    if let Some(text) = p.best.as_ref().map(|a| &a.reason).or(p.hint.as_ref()) {
        ui.label(RichText::new(text).size(15.).color(MINT));
    }
    let top = p.best.as_ref().map(|a| a.index);
    for (i, o) in d.options.iter().enumerate() {
        if i < 5 || top == Some(i) {
            row(ui, &o.id, &p.detail(i), top == Some(i));
        }
    }
    if d.options.len() > 5 {
        ui.label(format!("{} items in shop", d.options.len()));
    }
}
fn choices(ui: &mut Ui, n: &Night, s: &Screen, build: Option<&builds::Build>) {
    let best = PLANS.iter().find(|p| p.aspect == n.aspect).and_then(|p| {
        let mut d = Decision {
            kind: crate::replay::kind(&s.giver),
            options: s.options.clone(),
            ..Default::default()
        };
        for prior in n.screens.iter().take(n.screens.len().saturating_sub(1)) {
            if let Some(pick) = prior.pick() {
                apply(&mut d.held, pick);
            }
        }
        builds::run(p, build, |plan| d.rank_for(plan).ok().flatten())
    });
    for (i, o) in s.options.iter().take(5).enumerate() {
        let mut tags = vec![];
        if !o.rarity.is_empty() {
            tags.push(o.rarity.as_str());
        }
        if o.chosen == Some(true) {
            tags.push("Picked");
        }
        if o.blocked {
            tags.push("Locked");
        }
        let top = best.as_ref().is_some_and(|a| a.index == i);
        if top {
            tags.push("Build pick");
        }
        row(ui, &o.id, &tags.join("  ·  "), top);
    }
    if let Some(a) = best {
        ui.label(RichText::new(a.reason).size(14.).color(MUTED));
    }
}
fn row(ui: &mut Ui, id: &str, detail: &str, top: bool) {
    let color = if top { MINT } else { IVORY };
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::splat(40.), Sense::hover());
        icon(ui, id, r, color);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.;
            ui.add(Label::new(RichText::new(label(id)).font(bold(17.)).color(color)).truncate());
            if !detail.is_empty() {
                ui.label(RichText::new(detail).size(14.).color(MUTED));
            }
        });
    });
}
