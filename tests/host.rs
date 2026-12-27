use buddy_plugin_api::{General, PROTOCOL, Request, receive_settings, request};
use egui::{RawInput, Rect, pos2, vec2};
use std::process::{Command, Stdio};
#[test]
fn desktop_roundtrip() {
    let home = tempfile::tempdir().unwrap();
    let mut child = Command::new(
        std::env::var_os("HADES2_TEST_BINARY")
            .unwrap_or_else(|| env!("CARGO_BIN_EXE_hades2-buddy").into()),
    )
    .arg("--buddy-plugin-ui")
    .env("HADES2_SAVE_DIR", "./tests/none")
    .env("HADES2_BUDDY_HOME", home.path())
    .stdin(Stdio::piped())
    .stdout(Stdio::piped())
    .spawn()
    .unwrap();
    let mut input = child.stdin.take().unwrap();
    let mut output = child.stdout.take().unwrap();
    for (w, h) in [(1280, 800), (720, 412), (640, 480), (480, 320), (1400, 950)] {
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
        assert!(!result.frame.meshes.is_empty());
        assert!(result.frame.meshes.iter().all(|(_, m)| m.is_valid()));
    }
    request(&mut input, &Request::Exit).unwrap();
    assert!(child.wait().unwrap().success());
}
