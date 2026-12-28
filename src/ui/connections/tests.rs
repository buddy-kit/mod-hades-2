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
fn chronicle_defaults_to_recordings_and_keeps_game_history_opt_in() -> anyhow::Result<()> {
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
