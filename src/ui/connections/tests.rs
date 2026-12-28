use super::super::{App, Tab};
use super::*;
use peers::devices::Device;

fn deck() -> Device {
    Device {
        id: "peer".into(),
        label: "Deck".into(),
        trusted: true,
        following: false,
        sharing: false,
    }
}

#[test]
fn filter_before_sync_and_follow_live_rollover() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let lib = recordings::library(dir.path());
    let remote = lib.cache.join("peer/recordings");
    fs::create_dir_all(&lib.originals)?;
    fs::create_dir_all(&remote)?;
    let live = remote.join("night-remote.jsonl");
    fs::write(&live, [])?;
    fs::write(lib.originals.join("night-local1.archive"), [])?;
    let mut c = Connections {
        devices: vec![deck()],
        host: Host::Peer("peer".into()),
        ..Default::default()
    };
    c.scan_library(dir.path());
    assert!(c.entries.is_empty() && c.active.is_none());
    c.devices[0].following = true;
    c.scan_library(dir.path());
    assert_eq!(c.entries.len(), 1);
    assert_eq!(c.active.as_ref(), Some(&live));
    let archive = live.with_extension("archive");
    fs::rename(&live, &archive)?;
    c.scan_library(dir.path());
    assert_eq!(c.active.as_ref(), Some(&archive));
    let next = remote.join("night-second.jsonl");
    fs::write(&next, [])?;
    c.pinned = true;
    c.scan_library(dir.path());
    assert_eq!(c.active.as_ref(), Some(&archive));
    c.pinned = false;
    c.scan_library(dir.path());
    assert_eq!(c.active.as_ref(), Some(&next));
    c.host = Host::Local;
    c.reset_source();
    c.scan_library(dir.path());
    assert_eq!(c.entries.len(), 1);
    assert!(c.entries[0].1.starts_with(lib.originals));
    c.host = Host::All;
    c.scan_library(dir.path());
    assert_eq!(c.entries.len(), 3);
    Ok(())
}

#[test]
fn header_opens_trusted_device_before_first_recording() {
    for width in [480., 720., 1280.] {
        let ctx = Context::default();
        setup(&ctx);
        let mut app = App {
            tab: Tab::Builds,
            connections: Connections {
                devices: vec![deck()],
                local_name: "Mac".into(),
                ..Default::default()
            },
            ..Default::default()
        };
        let mut draw = |events| {
            app.connections.refreshed = Some(Instant::now());
            let frame = ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 600.))),
                    events,
                    ..Default::default()
                },
                |ctx| app.draw(ctx),
            );
            frame
                .shapes
                .iter()
                .filter_map(|s| {
                    if let Shape::Text(t) = &s.shape {
                        Some((t.galley.text().to_owned(), t.pos + t.galley.size() * 0.5))
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
        };
        let mut click = |name: &str| {
            draw(vec![]);
            let frame = draw(vec![]);
            let pos = frame
                .iter()
                .find(|(text, _)| text == name)
                .unwrap_or_else(|| panic!("missing {name} at {width}"))
                .1;
            assert!(pos.x > 0. && pos.x < width);
            for pressed in [true, false] {
                draw(vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    },
                ]);
            }
        };
        click("All Devices");
        click("Deck · Hades II off");
        let body = draw(vec![]);
        assert!(app.tab == Tab::History && app.connections.remote());
        assert!(body.iter().any(|(s, _)| s == "Share & follow Hades II"));
        assert!(!body.iter().any(|(s, _)| s.contains("first saved night")));
    }
}

#[test]
fn run_history_defaults_to_recordings_and_keeps_game_history_opt_in() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let lib = recordings::library(dir.path());
    fs::create_dir_all(&lib.originals)?;
    let mut c = Connections::default();
    c.scan_library(dir.path());
    assert!(c.recording_selected() && c.active.is_none());
    let live = lib.originals.join("night-first1.jsonl");
    let archive = lib.originals.join("night-older1.archive");
    fs::write(&live, [])?;
    fs::write(&archive, [])?;
    c.scan_library(dir.path());
    assert_eq!(c.active.as_ref(), Some(&live));
    let mut screen = 3;
    c.step_recording(1, &mut screen);
    assert_eq!(screen, 0);
    c.scan_library(dir.path());
    assert_eq!(c.active.as_ref(), Some(&archive));
    c.select(None, true);
    c.scan_library(dir.path());
    assert!(!c.recording_selected() && c.active.is_none());
    c.reset_source();
    c.scan_library(dir.path());
    assert_eq!(c.active.as_ref(), Some(&live));
    Ok(())
}

#[test]
fn current_save_can_only_fill_the_same_checkpoint() {
    let n = Night {
        number: 8,
        revision: 7,
        weapon: "WeaponTorch".into(),
        seconds: Some(106),
        depth: Some(6),
        outcome: "Checkpoint".into(),
        ..Default::default()
    };
    let mut live = Night {
        aspect: "TorchDetonateAspect".into(),
        health: Some([85, 85]),
        ..n.clone()
    };
    assert!(matching_checkpoint(&n, &live));
    live.seconds = Some(107);
    assert!(!matching_checkpoint(&n, &live));
    live.seconds = n.seconds;
    live.depth = Some(7);
    assert!(!matching_checkpoint(&n, &live));
    live.depth = n.depth;
    live.screens.push(crate::model::Screen {
        room: n.depth,
        giver: "DemeterUpgrade".into(),
        options: vec![],
    });
    assert!(!matching_checkpoint(&n, &live));
}

#[test]
fn run_history_opens_with_archive_advice_and_events() -> anyhow::Result<()> {
    use crate::{advisor::Advice, live::State};
    let (mut menu, _) = crate::bridge::parse(
        "1|8|boon|24/80|TorchDetonateAspect|ZeusWeaponBoon,Rare,,0|ZeusManaBoon,Common,,0|ZeusSprintBoon,Epic,,0",
    )?;
    menu.build = "Recorded test build".into();
    menu.best = Some(Advice {
        index: 1,
        title: "Mana".into(),
        reason: "Low Magick".into(),
    });
    let offered = Night {
        number: 17,
        aspect: "TorchDetonateAspect".into(),
        weapon: "WeaponTorch".into(),
        route: "Underworld".into(),
        depth: Some(2),
        seconds: Some(25),
        outcome: "Observed".into(),
        live: Some(State {
            prompt: Some(menu),
            ..Default::default()
        }),
        ..Default::default()
    };
    let mut picked = offered.clone();
    let live = picked.live.as_mut().unwrap();
    live.picks = 1;
    live.last_pick = "ZeusWeaponBoon".into();
    let root = tempfile::tempdir()?;
    let dir = recordings::library(root.path()).originals;
    fs::create_dir_all(&dir)?;
    fs::write(
        dir.join("night-sample12.archive"),
        format!(
            "{}\n{}\n",
            serde_json::to_string(&offered)?,
            serde_json::to_string(&picked)?
        ),
    )?;
    for (w, h) in [
        (480., 320.),
        (720., 412.),
        (1024., 768.),
        (1280., 800.),
        (1260., 864.),
        (1440., 960.),
    ] {
        let ctx = Context::default();
        setup(&ctx);
        let mut app = App::default();
        app.connections.scan_library(root.path());
        let mut draw = || {
            app.connections.last = Some(Instant::now());
            app.connections.refreshed = Some(Instant::now());
            ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(w, h))),
                    ..Default::default()
                },
                |ctx| app.draw(ctx),
            )
        };
        draw();
        let frame = draw();
        let find = |text: &str| {
            frame
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    Shape::Text(t) if t.galley.text() == text => {
                        let row = t.galley.rows.first()?;
                        Some(t.pos + vec2(row.pos.x + row.glyphs.first()?.pos.x, row.pos.y))
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("missing {text} at {w}"))
        };
        let title = find("Moros  ·  Night 17");
        assert!(find("Run History").y < title.y);
        assert!(title.y < 170.);
        if w < 700. {
            find("‹ Runs");
            find("Follow latest");
            continue;
        }
        assert!(find("#17  Moros").x < title.x);
        let pick = find("Picked");
        let suggest = find("Suggested");
        assert!(pick.y < suggest.y);
        assert!(suggest.x < w && suggest.y < h);
        assert!(pick.x > find("Heaven Strike").x);
        find("Recorded advice · Recorded test build");
        if w >= 1024. {
            let events = find("Offers");
            assert!(events.x > suggest.x && events.x < w);
            assert!(events.y > find("‹ Earlier").y);
            assert!(find("Low Magick").y < h && pick.y > h * 0.5);
        }
    }
    Ok(())
}
