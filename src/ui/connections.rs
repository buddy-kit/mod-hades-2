use super::art::*;
use crate::{model::Night, paths, peers, recordings};
use buddy_net::{
    invites::Published,
    replica::{Access, Replica},
};
use egui::*;
use std::{
    fs,
    path::PathBuf,
    sync::mpsc::{self, Receiver},
    time::{Duration, Instant, SystemTime},
};
type PairResult = anyhow::Result<(String, Option<Published>)>;
#[derive(Default)]
pub(super) struct Connections {
    peer: Option<Replica>,
    code: String,
    invite: Option<Published>,
    task: Option<Receiver<PairResult>>,
    notice: String,
    entries: Vec<(String, PathBuf, SystemTime)>,
    active: Option<PathBuf>,
    last: Option<Instant>,
    stamp: Option<SystemTime>,
    frames: Vec<Night>,
    cursor: Option<usize>,
}
impl Connections {
    pub fn local(&mut self) {
        self.active = None;
        self.cursor = None;
        self.stamp = None;
        self.frames.clear();
    }
    fn init(&mut self) {
        if self.peer.is_none() {
            match peers::replica() {
                Ok(p) => self.peer = Some(p),
                Err(e) => self.notice = e.to_string(),
            }
        }
    }
    fn spawn(
        &mut self,
        job: impl FnOnce() -> anyhow::Result<(String, Option<Published>)> + Send + 'static,
    ) {
        let (tx, rx) = mpsc::channel();
        self.task = Some(rx);
        self.notice = "Contacting Buddy…".into();
        std::thread::spawn(move || {
            let _ = tx.send(job());
        });
    }
    fn report(&mut self, result: anyhow::Result<()>) {
        self.notice = result.map_or_else(|e| e.to_string(), |_| "Updated Hades II access".into());
    }
    pub fn settings(&mut self, ui: &mut Ui, selected: Option<&crate::builds::Build>) {
        self.init();
        ui.label(RichText::new("Connections").font(heading(23.)).color(MINT));
        if let Some(rx) = &self.task
            && let Ok(result) = rx.try_recv()
        {
            self.task = None;
            match result {
                Ok((s, i)) => {
                    self.notice = s;
                    self.invite = i;
                }
                Err(e) => self.notice = e.to_string(),
            }
        }
        ui.label(&self.notice);
        let Some(p) = self.peer.clone() else { return };
        ui.label("Pair your own devices to exchange Hades II recordings. Keep Buddy open on both ends. One game can use the sync worker at a time.");
        if let Some(request) = p.incoming_pair() {
            ui.label(format!(
                "{} wants to pair. Check its ID before accepting.\n{}",
                request.name, request.id
            ));
            ui.horizontal(|ui| {
                for (allow, text) in [(true, "Accept"), (false, "Decline")] {
                    if ui.button(text).clicked() {
                        self.report(p.answer_pair(&request, allow));
                        self.invite = None;
                    }
                }
            });
        }
        if let Some(i) = &self.invite
            && i.valid()
        {
            ui.label(
                RichText::new(format!(
                    "{}   ·   expires in {}s",
                    i.code,
                    i.expires.saturating_sub(buddy_net::invites::now())
                ))
                .font(bold(22.))
                .color(GOLD),
            );
        }
        ui.add_enabled_ui(self.task.is_none(), |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button("Create code").clicked() {
                    let p = p.clone();
                    self.spawn(move || {
                        let i = peers::runtime()?.block_on(p.open_pairing())?;
                        peers::worker(&p);
                        Ok(("Waiting for approval".into(), Some(i)))
                    });
                }
                ui.add(
                    TextEdit::singleline(&mut self.code)
                        .desired_width(108.)
                        .hint_text("ABCD-EFGH")
                        .char_limit(9),
                );
                if ui.button("Pair").clicked() {
                    let p = p.clone();
                    let s = self.code.clone();
                    self.spawn(move || Ok((peers::connect(p, s)?, None)));
                }
            });
        });
        let mut devices = p.trusted_devices().unwrap_or_default();
        devices.extend(p.followed());
        devices.extend(p.readers());
        if let Some(b) = peers::incoming() {
            ui.horizontal_wrapped(|ui| {
                ui.label(format!("Remote overlay · {}", b.name));
                if ui.button("Use local plan").clicked() {
                    self.report(peers::clear());
                }
            });
        }
        for id in devices {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(format!(
                        "{} · {}",
                        p.device_name(&id).unwrap_or_default(),
                        &id[..10]
                    ))
                    .color(GOLD),
                )
                .on_hover_text(&id);
                if p.paired().contains(&id)
                    || p.followed().contains(&id)
                    || p.readers().contains(&id)
                {
                    if p.confirmed_pairs().contains(&id) {
                        let mut allow = p.settings_editors().contains(&id);
                        if ui.checkbox(&mut allow, "Allow overlay changes").changed() {
                            self.report(p.allow_settings(&id, allow));
                        }
                        if let Some(b) = selected
                            && ui
                                .add_enabled(
                                    self.task.is_none(),
                                    Button::new("Send selected build"),
                                )
                                .clicked()
                        {
                            let p = p.clone();
                            let to = id.clone();
                            let b = b.clone();
                            self.spawn(move || Ok((peers::send(&p, &to, &b)?, None)));
                        }
                    }
                    if ui.button("Disconnect Hades II").clicked() {
                        self.report(p.set(&id, Access::Forget));
                    }
                } else if ui.button("Share & follow Hades II").clicked() {
                    self.report(p.enable_trusted(&id));
                }
            });
        }
        if let Ok(id) = p.id() {
            ui.collapsing("This device", |ui| {
                ui.label(id);
            });
        }
        line(ui);
    }
    fn scan(&mut self) {
        if self
            .last
            .is_some_and(|t| t.elapsed() < Duration::from_secs(2))
        {
            return;
        }
        self.init();
        self.last = Some(Instant::now());
        let (Ok(root), Some(peer)) = (paths::data(), &self.peer) else {
            return;
        };
        let lib = recordings::library(&root);
        let mut folders = vec![("This device".to_owned(), lib.originals.clone())];
        for id in peer.followed() {
            let name = peer
                .device_name(&id)
                .unwrap_or_else(|| id[..10].to_string());
            folders.push((name, lib.cache.join(id).join("recordings")));
        }
        let mut entries = Vec::new();
        for (label, dir) in folders {
            for e in fs::read_dir(dir).into_iter().flatten().flatten() {
                let path = e.path();
                let name = e.file_name();
                let n = name.to_string_lossy();
                let live = (lib.live.as_ref().unwrap().accept)(&n);
                if (!live && !(lib.accept)(&n)) || !e.file_type().is_ok_and(|t| t.is_file()) {
                    continue;
                }
                if live && path.with_extension("archive").is_file() {
                    continue;
                }
                if let Ok(time) = e.metadata().and_then(|m| m.modified()) {
                    entries.push((
                        format!(
                            "{} · {} · {}",
                            label,
                            if live { "Live" } else { "Replay" },
                            &n[6..12]
                        ),
                        path,
                        time,
                    ));
                }
            }
        }
        entries.sort_by_key(|(_, p, t)| {
            (
                p.extension().is_none_or(|x| x != "jsonl"),
                std::cmp::Reverse(*t),
            )
        });
        self.entries = entries;
        if let Some(a) = &mut self.active
            && !a.exists()
            && a.with_extension("archive").exists()
        {
            a.set_extension("archive");
        }
    }
    pub fn source(&mut self, ui: &mut Ui, screen: &mut usize) -> Option<Night> {
        self.scan();
        let title = self
            .entries
            .iter()
            .find(|e| Some(&e.1) == self.active.as_ref())
            .map_or("Local profile", |e| e.0.as_str());
        let prev = self.active.clone();
        ComboBox::from_id_salt("Source")
            .selected_text(title)
            .width(ui.available_width().min(360.))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.active, None, "Local profile");
                for (name, path, _) in &self.entries {
                    ui.selectable_value(&mut self.active, Some(path.clone()), name);
                }
            });
        if self.active != prev {
            self.cursor = None;
            self.stamp = None;
            self.frames.clear();
            *screen = 0;
        }
        let active = self.active.as_ref()?;
        let Some((_, _, stamp)) = self.entries.iter().find(|e| e.1 == *active) else {
            ui.label("Source unavailable. Showing local history.");
            return None;
        };
        if Some(*stamp) != self.stamp
            && let Ok(f) = fs::File::open(active)
            && let Ok(rows) = recordings::read(&f)
        {
            self.frames = rows;
            self.stamp = Some(*stamp);
            if self.cursor.is_none() {
                *screen = self.frames.last()?.screens.len().saturating_sub(1);
            }
        }
        if self.frames.is_empty() {
            ui.label("Waiting for a complete checkpoint. Showing local history.");
            return None;
        }
        let end = self.frames.len() - 1;
        let mut i = self.cursor.unwrap_or(end).min(end);
        ui.horizontal_wrapped(|ui| {
            if ui.button("‹ Earlier").clicked() {
                i = i.saturating_sub(1);
                self.cursor = Some(i);
                *screen = 0;
            }
            ui.label(format!("Checkpoint {} / {}", i + 1, end + 1));
            if ui.button("Later ›").clicked() {
                i = (i + 1).min(end);
                self.cursor = Some(i);
                *screen = 0;
            }
            if ui
                .selectable_label(self.cursor.is_none(), "Follow latest")
                .clicked()
            {
                i = end;
                self.cursor = None;
                *screen = self.frames[i].screens.len().saturating_sub(1);
            }
        });
        self.frames.get(i).cloned()
    }
}
