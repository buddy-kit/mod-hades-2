use super::*;
use crate::{
    model::Profile,
    plans::{aspect, weapon},
};
use std::{
    io::{Read, Seek, SeekFrom},
    path::Path,
};

pub(super) struct Summary {
    stamp: SystemTime,
    number: u32,
    aspect: String,
    weapon: String,
    status: String,
    date: String,
    search: String,
}

// Read only the tail, even for long recordings. An incomplete live row is not a result.
fn last_frame(path: &Path) -> Option<Night> {
    let mut f = fs::File::open(path).ok()?;
    let len = f.metadata().ok()?.len();
    if len > 16 << 20 {
        return None;
    }
    let mut size = 4096;
    loop {
        let start = len.saturating_sub(size);
        f.seek(SeekFrom::Start(start)).ok()?;
        let mut bytes = Vec::new();
        (&mut f).take(len - start).read_to_end(&mut bytes).ok()?;
        if let Some(end) = bytes.iter().rposition(|b| *b == b'\n') {
            let begin = bytes[..end].iter().rposition(|b| *b == b'\n');
            if start == 0 || begin.is_some() {
                let row = &bytes[begin.map_or(0, |i| i + 1)..end];
                return (row.len() <= 256 << 10)
                    .then(|| serde_json::from_slice(row).ok())
                    .flatten();
            }
        }
        if start == 0 || size >= 512 << 10 {
            return None;
        }
        size *= 2;
    }
}
fn key(path: &Path) -> String {
    path.file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
fn star_file(path: &Path) -> Option<PathBuf> {
    Some(paths::data().ok()?.join("favorites").join(key(path)))
}
impl Summary {
    fn new(path: &Path, stamp: SystemTime) -> Self {
        let n = last_frame(path).unwrap_or_default();
        let kind = if path.extension().is_some_and(|s| s == "jsonl") {
            "Live"
        } else if n.number == 0 {
            "Waiting"
        } else if matches!(n.outcome.as_str(), "Checkpoint" | "Observed") {
            "Replay"
        } else {
            &n.outcome
        };
        let date = chrono::DateTime::<chrono::Local>::from(stamp);
        let search = format!(
            "{} {} {} {} {} {} {}",
            n.number,
            aspect(&n.aspect),
            weapon(&n.weapon),
            n.route,
            kind,
            date.format("%Y-%m-%d %b %d"),
            n.outcome
        )
        .to_lowercase();
        Self {
            stamp,
            number: n.number,
            aspect: n.aspect,
            weapon: n.weapon,
            status: format!("{kind}  ·  {}", timeline::clock(n.seconds)),
            date: date.format("%d %b %H:%M").to_string(),
            search,
        }
    }
}
impl Connections {
    pub(super) fn cache_row(&mut self, path: &Path, stamp: SystemTime) {
        if self.titles.get(path).is_some_and(|s| s.stamp == stamp) {
            return;
        }
        if star_file(path).is_some_and(|p| p.is_file()) {
            self.favorites.insert(key(path));
        }
        self.titles.insert(path.into(), Summary::new(path, stamp));
    }
    pub(super) fn filtered(&self) -> Vec<usize> {
        let q = self.filter.trim().to_lowercase();
        self.entries
            .iter()
            .enumerate()
            .filter(|(_, (device, p, _))| {
                (!self.starred || self.favorites.contains(&key(p)))
                    && (q.is_empty()
                        || device.to_lowercase().contains(&q)
                        || self.titles.get(p).is_some_and(|r| r.search.contains(&q)))
            })
            .map(|(i, _)| i)
            .collect()
    }
    pub(crate) fn recording_info(&self) -> String {
        let Some((device, p, _)) = self
            .entries
            .iter()
            .find(|e| Some(&e.1) == self.active.as_ref())
        else {
            return String::new();
        };
        format!("{}  ·  {}", device, self.titles[p].date)
    }
    pub(crate) fn favorite(&mut self, ui: &mut Ui) {
        let Some(path) = &self.active else { return };
        let id = key(path);
        let on = self.favorites.contains(&id);
        if ui
            .button(
                RichText::new(if on { "★" } else { "☆" })
                    .color(GOLD)
                    .size(18.),
            )
            .on_hover_text("Favorite on this device")
            .clicked()
        {
            self.favorite_error = true;
            if let Some(file) = star_file(path) {
                if on {
                    if fs::remove_file(file).is_ok() {
                        self.favorites.remove(&id);
                        self.favorite_error = false
                    }
                } else if fs::create_dir_all(file.parent().unwrap())
                    .and_then(|_| fs::File::create_new(file))
                    .is_ok()
                {
                    self.favorites.insert(id);
                    self.favorite_error = false;
                }
            }
        }
    }
    fn saved<'a>(&self, profile: &'a Profile) -> Vec<(usize, &'a Night)> {
        let q = self.filter.trim().to_lowercase();
        profile
            .current
            .iter()
            .chain(&profile.history)
            .enumerate()
            .filter(|(_, n)| {
                q.is_empty()
                    || format!(
                        "{} {} {} {} {}",
                        n.number,
                        aspect(&n.aspect),
                        weapon(&n.weapon),
                        n.route,
                        n.outcome
                    )
                    .to_lowercase()
                    .contains(&q)
            })
            .collect()
    }
    pub(crate) fn step_night(
        &mut self,
        step: isize,
        profile: &Profile,
        night: &mut usize,
        screen: &mut usize,
    ) {
        if !self.save_history {
            return self.step_recording(step, screen);
        }
        let rows = self.saved(profile);
        if rows.is_empty() {
            return;
        }
        let at = rows
            .iter()
            .position(|(i, _)| i == night)
            .map_or(0, |i| i.saturating_add_signed(step).min(rows.len() - 1));
        *night = rows[at].0;
        *screen = 0;
    }
    pub(crate) fn library_ui(
        &mut self,
        ui: &mut Ui,
        profile: &Profile,
        night: &mut usize,
        screen: &mut usize,
        scroll: bool,
    ) {
        self.scan();
        let narrow = ui.ctx().content_rect().width() < 700.;
        ui.horizontal(|ui| {
            ui.spacing_mut().button_padding = vec2(7., 4.);
            if ui.selectable_label(!self.save_history, "Runs").clicked() && self.save_history {
                self.filter.clear();
                self.select(self.entries.first().map(|e| e.1.clone()), false);
                *screen = 0;
            }
            if !self.remote()
                && ui
                    .selectable_label(self.save_history, "Game saves")
                    .on_hover_text("Game save history")
                    .clicked()
                && !self.save_history
            {
                self.filter.clear();
                self.select(None, true);
                *screen = 0;
            }
            if narrow && ui.button("Back").clicked() {
                self.drawer = false
            }
        });
        if self.save_history {
            ui.add(
                TextEdit::singleline(&mut self.filter)
                    .hint_text("Weapon, Aspect, result…")
                    .desired_width(f32::INFINITY),
            );
            let list = self.saved(profile);
            ui.label(
                RichText::new(format!("Local nights  {}", list.len()))
                    .font(heading(18.))
                    .color(GOLD),
            );
            line(ui);
            ScrollArea::vertical().id_salt("save-list").show(ui, |ui| {
                for (i, n) in list {
                    let footer = format!("{} · {}", n.outcome, timeline::clock(n.seconds));
                    if tile(
                        ui,
                        &n.aspect,
                        n.number,
                        weapon(&n.weapon),
                        &footer,
                        i == *night,
                        (scroll, false),
                    ) {
                        *night = i;
                        *screen = 0;
                        self.drawer = false;
                    }
                }
            });
            return;
        }
        ui.horizontal(|ui| {
            ui.add_sized(
                [ui.available_width() - 43., 26.],
                TextEdit::singleline(&mut self.filter).hint_text("Aspect, device, date…"),
            );
            if ui
                .selectable_label(self.starred, RichText::new("★").color(GOLD))
                .on_hover_text("Favorites only")
                .clicked()
            {
                self.starred = !self.starred;
            }
        });
        if self.favorite_error {
            ui.colored_label(GOLD, "Could not save favorite");
        }
        let list = self.filtered();
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("Runs  {}", list.len()))
                    .font(heading(19.))
                    .color(GOLD),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.selectable_label(!self.pinned, "Latest").clicked() {
                    self.filter.clear();
                    self.starred = false;
                    self.select(self.entries.first().map(|e| e.1.clone()), false);
                    *screen = 0;
                    self.drawer = false;
                }
            });
        });
        line(ui);
        if list.is_empty() {
            ui.colored_label(
                MUTED,
                if self.entries.is_empty() {
                    "No recordings yet"
                } else {
                    "No matching runs"
                },
            );
        }
        let mut next = None;
        ScrollArea::vertical()
            .id_salt("recorded-runs")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for i in list {
                    let (device, path, _) = &self.entries[i];
                    let r = &self.titles[path];
                    let selected = self.active.as_ref() == Some(path);
                    let subtitle = format!("{} · {}", r.status, weapon(&r.weapon));
                    let footer = format!("{}  ·  {}", device, r.date);
                    if tile(
                        ui,
                        &r.aspect,
                        r.number,
                        &subtitle,
                        &footer,
                        selected,
                        (scroll, self.favorites.contains(&key(path))),
                    ) {
                        next = Some(path.clone());
                    }
                }
            });
        if let Some(p) = next {
            if self.active.as_ref() != Some(&p) {
                self.select(Some(p), true);
                *screen = 0;
            }
            self.drawer = false;
        }
    }
}

fn tile(
    ui: &mut Ui,
    id: &str,
    number: u32,
    subtitle: &str,
    footer: &str,
    selected: bool,
    (scroll, starred): (bool, bool),
) -> bool {
    let (r, response) = ui.allocate_exact_size(vec2(ui.available_width(), 76.), Sense::click());
    if scroll && selected {
        response.scroll_to_me(Some(Align::Center));
    }
    if ui.is_rect_visible(r) {
        let p = ui.painter_at(r);
        let tint = if selected { MINT } else { IVORY };
        if selected || response.hovered() {
            p.rect_filled(r, 4., if selected { JADE } else { PANEL });
        }
        if selected {
            p.vline(r.left() + 1., r.y_range(), Stroke::new(3_f32, MINT));
        }
        icon(
            ui,
            id,
            Rect::from_center_size(r.left_center() + vec2(28., 0.), Vec2::splat(44.)),
            if selected { MINT } else { LINE },
        );
        let title = format!("#{number}  {}", aspect(id));
        if starred {
            p.text(
                r.right_top() - vec2(4., -4.),
                Align2::RIGHT_TOP,
                "★",
                bold(13.),
                GOLD,
            );
        }
        for (i, (text, font, color)) in [
            (title.as_str(), heading(16.), tint),
            (subtitle, bold(13.), IVORY),
            (footer, FontId::proportional(12.), MUTED),
        ]
        .into_iter()
        .enumerate()
        {
            let width = r.width() - 62. - if i == 0 && starred { 14. } else { 0. };
            let mut job = egui::text::LayoutJob::simple_singleline(text.into(), font, color);
            job.wrap.max_width = width.max(10.);
            job.wrap.max_rows = 1;
            let galley = ui.fonts_mut(|f| f.layout_job(job));
            p.galley(r.left_top() + vec2(56., 8. + i as f32 * 21.), galley, color);
        }
        response
            .clone()
            .on_hover_text(format!("{title}\n{subtitle}\n{footer}"));
    }
    response.clicked()
}

#[test]
fn summary_search_uses_last_complete_frame_and_local_favorites() -> anyhow::Result<()> {
    let root = tempfile::tempdir()?;
    let dir = recordings::library(root.path()).originals;
    fs::create_dir_all(&dir)?;
    let path = dir.join("night-sample12.jsonl");
    let mut n = Night {
        number: 42,
        seconds: Some(0),
        ..Default::default()
    };
    let start = serde_json::to_string(&n)?;
    n.aspect = "TorchDetonateAspect".into();
    n.seconds = Some(128);
    n.traits = vec!["uncommon".repeat(900)];
    fs::write(
        &path,
        format!("{start}\n{}\n{{", serde_json::to_string(&n)?),
    )?;
    assert_eq!(last_frame(&path), Some(n));
    let mut c = Connections {
        local_name: "simensis".into(),
        ..Default::default()
    };
    c.scan_library(root.path());
    assert_eq!(c.titles[&path].status, "Live  ·  2:08");
    for q in ["moros", "Simensis", "42"] {
        c.filter = q.into();
        assert_eq!(c.filtered(), vec![0]);
    }
    c.starred = true;
    c.favorites.clear();
    assert!(c.filtered().is_empty());
    c.favorites.insert(key(&path.with_extension("archive")));
    assert_eq!(c.filtered(), vec![0]);
    Ok(())
}
