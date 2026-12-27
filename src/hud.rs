//! Passive checkpoint targets in a click-through X11 / Gamescope window.
use crate::{
    advisor::satisfied,
    builds, collector,
    model::Night,
    plans::{PLANS, label},
};
use ab_glyph::{Font, FontRef, PxScale, ScaleFont, point};
use anyhow::{Context, Result};
use std::{thread, time::Duration};
use x11rb::{
    connection::Connection,
    protocol::{
        shape::{ConnectionExt as _, SK, SO},
        xproto::*,
    },
    wrapper::ConnectionExt as _,
};
const W: u16 = 346;
const H: u16 = 88;
fn targets(n: &Night) -> Option<[String; 3]> {
    let plan = PLANS.iter().find(|p| p.aspect == n.aspect)?;
    let picked = crate::peers::overlay();
    builds::run(plan, picked.as_ref(), |p| {
        let goals: Vec<_> = p
            .goals
            .iter()
            .filter(|g| !satisfied(&n.traits, g.1))
            .take(2)
            .map(|g| label(g.1[0]))
            .collect();
        if goals.is_empty() {
            return None;
        }
        Some([
            format!("{}   /   Night {}", p.name, n.number),
            format!("Seek   {}", goals[0]),
            goals
                .get(1)
                .map_or_else(|| "Last build target".into(), |s| format!("Then   {s}")),
        ])
    })
}
fn render(text: &[String; 3]) -> Result<Vec<u8>> {
    let fallback = FontRef::try_from_slice(crate::fonts::BOLD)?;
    let display = FontRef::try_from_slice(crate::fonts::DISPLAY)?;
    let body = crate::fonts::body()
        .and_then(|f| FontRef::try_from_slice(&f.bytes).ok())
        .unwrap_or_else(|| fallback.clone());
    let mut pixels = [35, 17, 15, 255].repeat(W as usize * H as usize);
    for y in 0..H as usize {
        for x in 0..W as usize {
            if x < 4 || y == 0 || x == W as usize - 1 || y == H as usize - 1 {
                let k = (y * W as usize + x) * 4;
                pixels[k..k + 3].copy_from_slice(&[154, 216, 110]);
            }
        }
    }
    for (i, s) in text.iter().enumerate() {
        let size = PxScale::from([19., 25., 19.][i]);
        let mut x = 15.;
        for c in s.chars() {
            let font = if i == 0 && display.glyph_id(c).0 != 0 {
                &display
            } else if body.glyph_id(c).0 != 0 {
                &body
            } else {
                &fallback
            };
            let scaled = font.as_scaled(size);
            let id = scaled.glyph_id(c);
            let g = id.with_scale_and_position(scaled.scale(), point(x, [23., 51., 75.][i]));
            x += scaled.h_advance(id);
            if x > W as f32 - 6. {
                break;
            }
            if let Some(outline) = font.outline_glyph(g) {
                let min = outline.px_bounds().min;
                outline.draw(|a, b, t| {
                    let x = a as i32 + min.x as i32;
                    let y = b as i32 + min.y as i32;
                    if x < 0 || y < 0 || x >= W as i32 || y >= H as i32 {
                        return;
                    }
                    let pos = (y as usize * W as usize + x as usize) * 4;
                    for (k, color) in [[130., 204., 244.], [201., 243., 128.], [217., 241., 250.]]
                        [i]
                        .iter()
                        .enumerate()
                    {
                        let dest = &mut pixels[pos + k];
                        *dest = (*dest as f32 * (1. - t) + color * t) as u8;
                    }
                });
            }
        }
    }
    Ok(pixels)
}
pub fn start() {
    thread::spawn(|| {
        if let Err(e) = show() {
            eprintln!("Checkpoint HUD unavailable: {e}");
        }
    });
}
fn show() -> Result<()> {
    let gamescope = std::env::var("XDG_CURRENT_DESKTOP")
        .is_ok_and(|s| s.to_lowercase().contains("gamescope"))
        || std::env::var_os("GAMESCOPE_WAYLAND_DISPLAY").is_some();
    let (conn, index) = x11rb::connect(gamescope.then_some(":0"))?;
    let screen = &conn.setup().roots[index];
    let win = conn.generate_id()?;
    let gc = conn.generate_id()?;
    let (depth, visual, width, height) = if gamescope {
        let v = screen
            .allowed_depths
            .iter()
            .filter(|d| d.depth == 32)
            .flat_map(|d| &d.visuals)
            .find(|v| {
                v.class == VisualClass::TRUE_COLOR && v.red_mask == 0xff0000 && v.blue_mask == 255
            })
            .context("ARGB visual")?;
        (
            32,
            v.visual_id,
            screen.width_in_pixels,
            screen.height_in_pixels,
        )
    } else {
        (screen.root_depth, screen.root_visual, W, H)
    };
    anyhow::ensure!(matches!(depth, 24 | 32), "unsupported display");
    let map = conn.generate_id()?;
    conn.create_colormap(ColormapAlloc::NONE, map, screen.root, visual)?
        .check()?;
    let pos = if gamescope { 0 } else { 14 };
    conn.create_window(
        depth,
        win,
        screen.root,
        pos,
        pos,
        width,
        height,
        0,
        WindowClass::INPUT_OUTPUT,
        visual,
        &CreateWindowAux::new()
            .override_redirect(1)
            .background_pixel(0)
            .border_pixel(0)
            .colormap(map),
    )?
    .check()?;
    conn.shape_rectangles(SO::SET, SK::INPUT, ClipOrdering::UNSORTED, win, 0, 0, &[])?
        .check()?;
    conn.change_property8(
        PropMode::REPLACE,
        win,
        AtomEnum::WM_NAME,
        AtomEnum::STRING,
        b"Hades II Buddy",
    )?;
    if gamescope {
        let atom = conn
            .intern_atom(false, b"GAMESCOPE_EXTERNAL_OVERLAY")?
            .reply()?
            .atom;
        conn.change_property32(PropMode::REPLACE, win, atom, AtomEnum::CARDINAL, &[1])?
            .check()?;
    }
    conn.create_gc(gc, win, &CreateGCAux::new())?.check()?;
    let mut watch = collector::Watch::default();
    let mut night = None;
    let mut visible = false;
    let mut previous = None;
    loop {
        match watch.poll() {
            Ok(Some((_, p))) => night = p.current,
            Err(_) => night = None,
            _ => (),
        }
        let next = night.as_ref().and_then(targets);
        if let Some(lines) = next {
            if previous.as_ref().is_none_or(|(s, _)| s != &lines) {
                let pixels = render(&lines)?;
                previous = Some((lines, pixels));
            }
            if !visible {
                conn.map_window(win)?.check()?;
                visible = true;
            }
            let offset = if gamescope { 14 } else { 0 };
            conn.put_image(
                ImageFormat::Z_PIXMAP,
                win,
                gc,
                W,
                H,
                offset,
                offset,
                0,
                depth,
                &previous.as_ref().unwrap().1,
            )?
            .check()?;
        } else if visible {
            conn.unmap_window(win)?.check()?;
            visible = false;
        }
        conn.flush()?;
        thread::sleep(Duration::from_secs(2));
    }
}
#[test]
fn renders_bgra() {
    let data = render(&["Path".into(), "Boon".into(), "Second".into()]).unwrap();
    assert_eq!(data.len(), W as usize * H as usize * 4);
    assert!(data.as_chunks::<4>().0.iter().any(|p| p[1] > 230));
}
