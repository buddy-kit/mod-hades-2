use buddy_plugin_api::{General, PROTOCOL, Request, receive_settings, request};
use egui::{Event, Key, RawInput, Rect, pos2, vec2};
use std::process::{Command, Stdio};
#[test]
fn desktop_roundtrip() {
    let home = tempfile::tempdir().unwrap();
    let icons = std::env::var_os("HADES2_TEST_ART");
    let dir = home.path().join("library/recordings");
    std::fs::create_dir_all(&dir).unwrap();
    let replay = dir.join("night-sample12.archive");
    if let Some(record) = std::env::var_os("HADES2_TEST_RECORDING") {
        std::fs::copy(record, &replay).unwrap();
    } else {
        let rows=(1..=3).map(|depth|serde_json::json!({
            "number":7,"revision":0,"weapon":"WeaponTorch","aspect":"TorchDetonateAspect",
            "route":"Underworld","seconds":depth*10,"depth":depth,"outcome":"Checkpoint","traits":[],"screens":[]
        }).to_string()+"\n").collect::<String>();
        std::fs::write(&replay, rows).unwrap();
    }
    if let Some(path) = &icons {
        std::fs::create_dir(home.path().join("cache")).unwrap();
        std::fs::copy(path, home.path().join("cache/boons-v1.bin")).unwrap();
    }
    let mut child = Command::new(
        std::env::var_os("HADES2_TEST_BINARY")
            .unwrap_or_else(|| env!("CARGO_BIN_EXE_hades2-buddy").into()),
    )
    .arg("--buddy-plugin-ui")
    .env("HADES2_CONTENT", home.path())
    .env("HADES2_SAVE_DIR", "./tests/none")
    .env("HADES2_BUDDY_HOME", home.path())
    .stdin(Stdio::piped())
    .stdout(Stdio::piped())
    .spawn()
    .unwrap();
    let mut input = child.stdin.take().unwrap();
    let mut output = child.stdout.take().unwrap();
    let mut painted = false;
    let sizes = [(1280, 800), (720, 412), (640, 480), (480, 320), (1400, 950)];
    for (w, h) in sizes.into_iter().chain(std::iter::repeat_n(
        (1280, 800),
        if icons.is_some() { 10 } else { 0 },
    )) {
        let raw = RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0., 0.), vec2(w as f32, h as f32))),
            ..Default::default()
        };
        request(
            &mut input,
            &Request::SettingsWindow {
                protocol: PROTOCOL,
                input: raw,
                closing: false,
                multiple: true,
                general: General::default(),
            },
        )
        .unwrap();
        let (result, _) = receive_settings(&mut output).unwrap();
        painted |= result.frame.textures.set.iter().any(|(id, delta)| {
            delta.image.size() == [60, 60]
                && result.frame.meshes.iter().any(|(_, m)| m.texture_id == *id)
        });
        assert!(!result.frame.meshes.is_empty());
        assert!(result.frame.meshes.iter().all(|(_, m)| m.is_valid()));
    }
    // Scrub an archive and verify that marking it never changes the recording.
    let mut send_key = |key, (w, h): (i32, i32)| {
        let events = [true, false]
            .into_iter()
            .map(|pressed| Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: Default::default(),
            })
            .collect();
        let raw = RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0., 0.), vec2(w as f32, h as f32))),
            events,
            ..Default::default()
        };
        request(
            &mut input,
            &Request::SettingsWindow {
                protocol: PROTOCOL,
                input: raw,
                closing: false,
                multiple: true,
                general: General::default(),
            },
        )
        .unwrap();
        let (window, change) = receive_settings(&mut output).unwrap();
        assert!(!window.open_games);
        assert!(!window.frame.meshes.is_empty());
        assert!(window.frame.meshes.iter().all(|(_, m)| m.is_valid()));
        change
    };
    let original = std::fs::read(&replay).unwrap();
    assert_eq!(send_key(Key::Tab, (1280, 800)), None);
    for size in sizes {
        for key in [Key::Home, Key::PageDown, Key::End, Key::PageUp] {
            assert_eq!(send_key(key, size), None);
        }
    }
    let mut press = |key| send_key(key, (720, 412));
    for key in [Key::Home, Key::ArrowRight, Key::M] {
        assert_eq!(press(key), None);
    }
    assert_eq!(
        std::fs::read(home.path().join("bookmarks/night-sample12.json")).unwrap(),
        b"[1]"
    );
    assert_eq!(std::fs::read(replay).unwrap(), original);
    // Browse every section, then change a shared preference only on confirm.
    for key in [
        Key::Tab,
        Key::ArrowDown,
        Key::PageDown,
        Key::PageDown,
        Key::PageDown,
    ] {
        assert_eq!(press(key), None);
    }
    assert_eq!(
        press(Key::Enter),
        Some(General {
            prerelease: true,
            scale_step: 0
        })
    );
    request(&mut input, &Request::Exit).unwrap();
    assert!(child.wait().unwrap().success());
    if icons.is_some() {
        assert!(painted, "no boon texture was drawn in the host");
    }
}

#[test]
fn import_is_scoped_and_failed_update_preserves_library() {
    let home = tempfile::tempdir().unwrap();
    let exe = std::env::var_os("HADES2_TEST_BINARY")
        .unwrap_or_else(|| env!("CARGO_BIN_EXE_hades2-buddy").into());
    let run = |s: &str| {
        Command::new(&exe)
            .args(["--import", s])
            .env("HADES2_BUDDY_HOME", home.path())
            .env("HADES2_CONTENT", home.path())
            .output()
            .unwrap()
            .status
            .success()
    };
    assert!(run(
        "https://brokenbuilds.gg/hades-ii/tools/boon-synergy-explorer?weapon=witch-staff&aspect=aspect-of-momus&boons=zeus-heaven-strike"
    ));
    let path = home.path().join("builds-v1.json");
    let original = std::fs::read(&path).unwrap();
    assert!(!run("http://invalid.local"));
    assert_eq!(std::fs::read(path).unwrap(), original);
    assert_eq!(std::fs::read_dir(home.path()).unwrap().count(), 1);
}
