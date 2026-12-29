use egui::*;
use std::f32::consts::TAU;

pub const INK: Color32 = Color32::from_rgb(15, 16, 34);
pub const PANEL: Color32 = Color32::from_rgb(31, 29, 53);
pub const LINE: Color32 = Color32::from_rgb(76, 67, 103);
pub const GOLD: Color32 = Color32::from_rgb(244, 204, 130);
pub const IVORY: Color32 = Color32::from_rgb(250, 241, 217);
pub const MINT: Color32 = Color32::from_rgb(128, 243, 201);
pub const MUTED: Color32 = Color32::from_rgb(190, 179, 211);
pub const JADE: Color32 = Color32::from_rgb(24, 62, 62);
pub const LILAC: Color32 = Color32::from_rgb(194, 157, 251);

pub fn heading(n: f32) -> FontId {
    FontId::new(n, FontFamily::Name("Caesar Dressing".into()))
}
pub fn bold(n: f32) -> FontId {
    FontId::new(n, FontFamily::Name("Strong".into()))
}
fn definitions(local: Option<&'static [u8]>) -> FontDefinitions {
    let mut f = FontDefinitions::default();
    let body = FontFamily::Proportional;
    for (name, bytes, family) in [
        ("Lato", crate::fonts::REGULAR, body.clone()),
        ("Strong", crate::fonts::BOLD, bold(15.).family),
    ] {
        f.font_data
            .insert(name.into(), FontData::from_static(bytes).into());
        let mut stack = f.families[&body].clone();
        stack.insert(0, name.into());
        f.families.insert(family, stack);
    }
    if let Some(bytes) = local {
        let name = "P22 Underground SC Heavy";
        f.font_data
            .insert(name.into(), FontData::from_static(bytes).into());
        for stack in f.families.values_mut() {
            stack.insert(0, name.into());
        }
    }
    let mut stack = f.families[&body].clone();
    stack.insert(0, "Caesar Dressing".into());
    f.font_data.insert(
        "Caesar Dressing".into(),
        FontData::from_static(crate::fonts::DISPLAY).into(),
    );
    f.families.insert(heading(15.).family, stack);
    f
}
pub fn setup(ctx: &Context) {
    ctx.set_fonts(definitions(crate::fonts::body()));
    ctx.style_mut(|s| {
        s.visuals = Visuals::dark();
        s.visuals.override_text_color = Some(IVORY);
        s.visuals.window_fill = PANEL;
        s.visuals.panel_fill = INK;
        s.visuals.faint_bg_color = PANEL;
        s.visuals.selection.bg_fill = JADE;
        s.visuals.selection.stroke = Stroke::new(1_f32, MINT);
        s.visuals.widgets.inactive.weak_bg_fill = PANEL;
        s.visuals.widgets.hovered.weak_bg_fill = JADE;
        s.visuals.widgets.hovered.bg_stroke = Stroke::new(1_f32, MINT);
        s.visuals.widgets.active.weak_bg_fill = JADE;
        s.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1_f32, LINE);
        s.spacing.item_spacing = vec2(8., 6.);
        s.spacing.button_padding = vec2(10., 6.);
        s.text_styles
            .insert(TextStyle::Body, FontId::proportional(16.));
        s.text_styles.insert(TextStyle::Heading, heading(23.));
        s.text_styles.insert(TextStyle::Button, bold(15.));
    });
}
#[test]
fn body_face_never_displaces_headings_or_removes_fallbacks() {
    let base = definitions(None);
    let custom = definitions(Some(crate::fonts::BOLD));
    for family in [
        FontFamily::Proportional,
        FontFamily::Monospace,
        bold(16.).family,
    ] {
        let stack = &custom.families[&family];
        assert_eq!(stack[0], "P22 Underground SC Heavy");
        assert_eq!(stack[1..], base.families[&family]);
    }
    for f in [base, custom] {
        let stack = &f.families[&heading(19.).family];
        assert_eq!(stack[0], "Caesar Dressing");
        assert_eq!(stack[1..], f.families[&FontFamily::Proportional]);
    }
}

fn star(p: &Painter, c: Pos2, r: f32, col: Color32) {
    for (a, b) in [(0.23, 1.), (0.82, 0.22)] {
        p.add(Shape::convex_polygon(
            vec![
                c - vec2(r * a, 0.),
                c - vec2(0., r * b),
                c + vec2(r * a, 0.),
                c + vec2(0., r * b),
            ],
            col,
            Stroke::NONE,
        ));
    }
}
pub fn sky(p: &Painter, r: Rect) {
    let mut m = Mesh::default();
    for (pos, color) in [
        (r.left_top(), Color32::from_rgb(38, 28, 64)),
        (r.right_top(), Color32::from_rgb(19, 53, 62)),
        (r.left_bottom(), INK),
        (r.right_bottom(), Color32::from_rgb(27, 25, 52)),
    ] {
        m.colored_vertex(pos, color)
    }
    m.add_triangle(0, 1, 2);
    m.add_triangle(1, 2, 3);
    p.add(m);
    for i in 1..100 {
        let c = r.min
            + vec2(
                ((i * 1193) % 1021) as f32 / 1021. * r.width(),
                ((i * 967) % 701) as f32 / 701. * r.height(),
            );
        if i % 13 == 0 {
            star(p, c, 3.8, GOLD.gamma_multiply(0.7))
        } else {
            p.circle_filled(c, 0.8, MINT.gamma_multiply(0.5));
        }
    }
}
pub fn moon(p: &Painter, c: Pos2, r: f32) {
    for (scale, col) in [(1., GOLD), (0.89, MINT), (0.62, LINE)] {
        p.circle_stroke(c, r * scale, Stroke::new(r * 0.012, col));
    }
    for i in 0..48 {
        let a = Vec2::angled(TAU * i as f32 / 48.);
        p.line_segment(
            [
                c + a * r * 0.9,
                c + a * r * if i % 3 == 0 { 1. } else { 0.94 },
            ],
            Stroke::new(r * 0.011, GOLD),
        );
    }
    for j in 0..2 {
        let mut points = vec![];
        for i in 0..=4 {
            points.push(c + Vec2::angled(TAU * (i as f32 / 4. + j as f32 / 8.)) * r * 0.86)
        }
        p.add(Shape::line(points, Stroke::new(r * 0.012, LILAC)));
    }
    p.circle_filled(c, r * 0.55, INK);
    p.circle_filled(c, r * 0.46, MINT);
    p.circle_filled(c + vec2(0.15, -0.13) * r, r * 0.41, INK);
    star(p, c + vec2(0.18, -0.12) * r, r * 0.29, GOLD);
    for i in 0..4 {
        star(
            p,
            c + Vec2::angled(TAU * i as f32 / 4.) * r,
            r * 0.15,
            IVORY,
        )
    }
}
pub fn line(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 9.), Sense::hover());
    let p = ui.painter();
    let c = r.center();
    for end in [r.left_center(), r.right_center()] {
        let t = (end - c).normalized();
        p.line_segment([c + t * 11., end], Stroke::new(1_f32, LINE));
    }
    star(p, c, 5., GOLD)
}
pub fn diamond(p: &Painter, c: Pos2, r: f32, col: Color32, selected: bool) {
    p.add(Shape::convex_polygon(
        (0..4)
            .map(|i| c + Vec2::angled(i as f32 * TAU / 4.) * r)
            .collect(),
        if selected { JADE } else { INK },
        Stroke::new(1.3_f32, col),
    ));
    if selected {
        star(p, c, r * 0.66, MINT)
    }
}
// Match hidden stat changes to reward art without changing the recorded trait.
fn sprite_id(id: &str) -> &str {
    match id {
        "RoomRewardMaxHealthTrait" | "MaxHealthDropBig" => "MaxHealthDrop",
        "RoomRewardEmptyMaxHealthTrait" => "EmptyMaxHealth",
        "RoomRewardMaxManaTrait" | "MaxManaDropBig" => "MaxManaDrop",
        "RoomMoneyDrop" | "RoomMoneyBigDrop" | "RoomMoneyTripleDrop" => "MoneyDrop",
        "HealBigDrop" | "HealDropRange" => "RoomRewardHealDrop",
        "MetaCurrencyBigDrop" => "MetaCurrencyDrop",
        "MetaCardPointsCommonBigDrop" => "MetaCardPointsCommonDrop",
        "MinorTalentDrop" => "TalentDrop",
        "StackUpgradeBig" => "StackUpgrade",
        _ => id,
    }
}

#[test]
fn loadout_uses_reward_textures_without_changing_trait_names() {
    let ctx = Context::default();
    setup(&ctx);
    let mut ids = Vec::new();
    let frame = ctx.run(RawInput::default(), |ctx| {
        CentralPanel::default().show(ctx, |ui| {
            for (recorded, asset, title) in [
                (
                    "HadesAndPersephoneKeepsake",
                    "HadesAndPersephoneKeepsake",
                    "Jeweled Pom",
                ),
                ("HealBigDrop", "RoomRewardHealDrop", "Large heal"),
                ("RoomMoneyTripleDrop", "MoneyDrop", "Substantial Bounty"),
                ("RoomRewardMaxHealthTrait", "MaxHealthDrop", "Max Health"),
                ("RoomRewardMaxManaTrait", "MaxManaDrop", "Max Magick"),
            ] {
                let handle = ctx.load_texture(
                    asset,
                    ColorImage::filled([8, 12], MINT),
                    TextureOptions::LINEAR,
                );
                ids.push(handle.id());
                ctx.data_mut(|d| d.insert_temp(Id::new(("sprite", asset)), handle));
                let (r, _) = ui.allocate_exact_size(Vec2::splat(35.), Sense::hover());
                icon(ui, recorded, r, LINE);
                assert_eq!(crate::plans::label(recorded), title);
            }
        });
    });
    let meshes = ctx.tessellate(frame.shapes, frame.pixels_per_point);
    for id in ids {
        assert!(
            meshes.iter().any(
                |m| matches!(&m.primitive, epaint::Primitive::Mesh(mesh) if mesh.texture_id==id)
            )
        );
    }
}

pub fn icon(ui: &Ui, id: &str, r: Rect, tint: Color32) {
    let p = ui.painter();
    p.rect_filled(r, 6., INK);
    let sprite = sprite_id(id);
    let key = Id::new(("sprite", sprite));
    let tex = ui
        .ctx()
        .data(|d| d.get_temp::<TextureHandle>(key))
        .or_else(|| {
            let img = crate::icons::IMAGES.get()?.get(sprite)?;
            let handle = ui
                .ctx()
                .load_texture(sprite, img.clone(), TextureOptions::LINEAR);
            ui.ctx().data_mut(|d| d.insert_temp(key, handle.clone()));
            Some(handle)
        });
    if let Some(t) = tex {
        let size = t.size_vec2();
        let scale = (r.shrink(1.).size() / size).min_elem();
        p.image(
            t.id(),
            Rect::from_center_size(r.center(), size * scale),
            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
            Color32::WHITE,
        );
    } else {
        diamond(p, r.center(), r.height() * 0.39, tint, false);
        p.text(
            r.center(),
            Align2::CENTER_CENTER,
            crate::plans::god(id)
                .unwrap_or(id)
                .chars()
                .next()
                .unwrap_or('?'),
            heading(r.height() * 0.39),
            tint,
        );
    }
    p.rect_stroke(
        r,
        6.,
        Stroke::new(1.2_f32, tint.gamma_multiply(0.8)),
        StrokeKind::Inside,
    );
}

pub fn card(ui: &mut Ui, id: &str, detail: &str, selected: bool, width: f32) -> Response {
    let tint = match crate::plans::god(id) {
        Some("Zeus") => Color32::from_rgb(183, 218, 255),
        Some("Hera") => LILAC,
        Some("Hestia" | "Ares") => Color32::from_rgb(255, 154, 132),
        Some("Demeter" | "Poseidon") => Color32::from_rgb(133, 222, 239),
        Some("Aphrodite") => Color32::from_rgb(255, 157, 209),
        _ => GOLD,
    };
    let height = if detail.is_empty() { 38. } else { 53. };
    let (r, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    if ui.is_rect_visible(r) {
        let active = selected || response.hovered() || response.has_focus();
        let p = ui.painter_at(r);
        let c = if active { MINT } else { tint };
        p.rect_filled(
            r,
            5.,
            if selected {
                JADE
            } else {
                Color32::from_rgb(12, 14, 28)
            },
        );
        p.rect_stroke(
            r,
            5.,
            Stroke::new(
                if active { 1.6_f32 } else { 0.8 },
                if active { MINT } else { LINE },
            ),
            StrokeKind::Inside,
        );
        let ir = Rect::from_min_size(r.min + vec2(4., 4.), Vec2::splat(height - 8.));
        icon(ui, id, ir, c);
        let x = r.left() + height + 4.;
        let label = crate::plans::label(id);
        let font = bold(if width < 172. { 13. } else { 15. });
        let name = p.layout_no_wrap(label, font, if selected { MINT } else { IVORY });
        let mut size = name.size();
        let limit = r.right() - x - 5.;
        if size.x > limit && limit > 0. {
            size *= limit / size.x;
        }
        let y = r.center().y - if detail.is_empty() { 0. } else { 9. };
        if name.size().x > limit {
            p.text(
                pos2(x, y),
                Align2::LEFT_CENTER,
                crate::plans::label(id),
                bold(size.y.max(11.) * 0.83),
                IVORY,
            );
        } else {
            p.galley(pos2(x, y - size.y / 2.), name, IVORY);
        }
        if !detail.is_empty() {
            p.text(pos2(x, y + 18.), Align2::LEFT_CENTER, detail, bold(13.), c);
        }
    }
    response.on_hover_text(crate::plans::label(id))
}
