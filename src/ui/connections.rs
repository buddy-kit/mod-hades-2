use super::{
    art::*,
    settings::{Section, Settings, group, note},
};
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
#[derive(Default, PartialEq, Clone)]
enum Host {
    #[default]
    All,
    Local,
    Peer(String),
}
mod timeline;
type PairResult = anyhow::Result<(String, Option<Published>)>;
#[derive(Default)]
pub(super) struct Connections {
    peer: Option<Replica>,
    code: String,
    invite: Option<Published>,
    pending: Option<buddy_net::replica::PairRequest>,
    checking: Option<Receiver<Option<buddy_net::replica::PairRequest>>>,
    checked: Option<Instant>,
    task: Option<Receiver<PairResult>>,
    notice: String,
    host: Host,
    devices: Vec<peers::devices::Device>,
    local_name: String,
    refreshed: Option<Instant>,
    pinned: bool,
    save_history: bool,
    entries: Vec<(String, PathBuf, SystemTime)>,
    titles: std::collections::HashMap<PathBuf, String>,
    active: Option<PathBuf>,
    last: Option<Instant>,
    stamp: Option<SystemTime>,
    frames: Vec<Night>,
    cursor: Option<usize>,
    transport: timeline::Transport,
}
impl Connections {
    pub fn local_live(&mut self) -> bool {
        self.local_name = peers::name();
        self.scan();
        self.active
            .as_ref()
            .and_then(|p| p.extension())
            .is_some_and(|s| s == "jsonl")
    }
    pub fn recording_selected(&self) -> bool {
        !self.save_history
    }
    pub fn remote(&self) -> bool {
        matches!(self.host, Host::Peer(_))
    }
    pub fn step_recording(&mut self, step: isize, screen: &mut usize) {
        let Some(i) = self
            .entries
            .iter()
            .position(|e| Some(&e.1) == self.active.as_ref())
        else {
            return;
        };
        let j = i.saturating_add_signed(step).min(self.entries.len() - 1);
        if i != j {
            self.select(Some(self.entries[j].1.clone()), true);
            *screen = 0;
        }
    }
    fn select(&mut self, path: Option<PathBuf>, pinned: bool) {
        self.save_history = pinned && path.is_none();
        self.pinned = pinned;
        self.active = path;
        self.cursor = None;
        self.stamp = None;
        self.frames.clear();
        self.restore_marks();
    }
    fn reset_source(&mut self) {
        self.select(None, false);
        self.entries.clear();
        self.last = None;
    }
    fn current(&self) -> Option<&peers::devices::Device> {
        let Host::Peer(id) = &self.host else {
            return None;
        };
        self.devices.iter().find(|d| d.id == *id)
    }
    fn refresh(&mut self) {
        if self
            .refreshed
            .is_some_and(|t| t.elapsed() < Duration::from_secs(2))
        {
            return;
        }
        self.init();
        self.refreshed = Some(Instant::now());
        self.local_name = peers::name();
        if let Some(p) = &self.peer {
            match peers::devices::list(p, &self.local_name) {
                Ok(rows) => self.devices = rows,
                Err(e) => {
                    self.devices.clear();
                    self.notice = e.to_string();
                }
            }
        }
        self.last = None;
    }
    pub fn picker(
        &mut self,
        ui: &mut Ui,
        tab: &mut super::Tab,
        screen: &mut usize,
        settings: &mut Settings,
    ) {
        self.refresh();
        ui.ctx().request_repaint_after(Duration::from_secs(2));
        let title = match &self.host {
            Host::All => "All Devices",
            Host::Local => &self.local_name,
            Host::Peer(_) => self.current().map_or("Unavailable", |d| d.label.as_str()),
        };
        let mut next = None;
        ComboBox::from_id_salt("devices")
            .selected_text(RichText::new(title).color(MINT))
            .width(176.)
            .truncate()
            .show_ui(ui, |ui| {
                if ui
                    .selectable_label(self.host == Host::All, "All Devices")
                    .clicked()
                {
                    next = Some(Host::All);
                }
                if ui
                    .selectable_label(
                        self.host == Host::Local,
                        format!("{} · This device", self.local_name),
                    )
                    .clicked()
                {
                    next = Some(Host::Local);
                }
                for d in &self.devices {
                    let host = Host::Peer(d.id.clone());
                    if ui
                        .selectable_label(
                            self.host == host,
                            format!("{} · {}", d.label, d.status()),
                        )
                        .on_hover_text(&d.id)
                        .clicked()
                    {
                        next = Some(host);
                    }
                }
                ui.separator();
                if ui.button("Manage devices…").clicked() {
                    *tab = super::Tab::Settings;
                    settings.switch(ui.ctx(), Section::Connections);
                    ui.close();
                }
            });
        if let Some(host) = next {
            self.host = host;
            self.reset_source();
            *screen = 0;
            *tab = super::Tab::History;
        }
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
        self.refreshed = None;
        self.notice = result.map_or_else(|e| e.to_string(), |_| "Updated Hades II access".into());
    }
    pub fn settings(
        &mut self,
        ui: &mut Ui,
        nav: &mut Settings,
        selected: Option<&crate::builds::Build>,
    ) {
        self.init();
        group(ui, "Devices");
        if let Some(rx) = &self.task
            && let Ok(result) = rx.try_recv()
        {
            self.task = None;
            self.refreshed = None;
            match result {
                Ok((s, i)) => {
                    self.notice = s;
                    self.invite = i;
                }
                Err(e) => self.notice = e.to_string(),
            }
        }
        if !self.notice.is_empty() {
            ui.colored_label(MINT, &self.notice);
        }
        let Some(p) = self.peer.clone() else { return };
        ui.ctx().request_repaint_after(Duration::from_millis(500));
        if let Some(rx) = &self.checking
            && let Ok(next) = rx.try_recv()
        {
            self.pending = next;
            self.checking = None;
        }
        if self.checking.is_none()
            && self
                .checked
                .is_none_or(|t| t.elapsed() >= Duration::from_secs(1))
        {
            let (tx, rx) = mpsc::channel();
            let peer = p.clone();
            std::thread::spawn(move || {
                let _ = tx.send(peers::pending(&peer));
            });
            self.checking = Some(rx);
            self.checked = Some(Instant::now());
        }
        if let Some(request) = self.pending.clone() {
            note(
                ui,
                format!(
                    "{} wants to pair. Check its ID before accepting.",
                    request.name
                ),
            );
            ui.add(Label::new(&request.id).wrap());
            ui.push_id(&request.id, |ui| {
                for (allow, text) in [(true, "Accept"), (false, "Decline")] {
                    if nav.action(ui, text, "Device request") {
                        self.report(peers::answer(&p, &request, allow));
                        self.pending = None;
                        self.checking = None;
                        self.invite = None;
                    }
                }
            });
        }
        if let Some(b) = peers::incoming() {
            note(ui, format!("Remote overlay · {}", b.name));
            if nav.action(ui, "Use local plan", "Clear override") {
                self.report(peers::clear());
            }
        }
        let devices = peers::devices::list(&p, &self.local_name).unwrap_or_default();
        if devices.is_empty() {
            note(
                ui,
                "No paired devices yet. Create a code or enter one below.",
            );
        }
        let confirmed = p.confirmed_pairs();
        let editors = p.settings_editors();
        for d in devices {
            let id = d.id.clone();
            ui.push_id(&id, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(&d.label).font(heading(18.)).color(IVORY))
                        .on_hover_text(&id);
                    note(ui, format!("{}  ·  {}", &id[..10], d.status()));
                });
                if d.following || d.sharing {
                    if confirmed.contains(&id) {
                        let allow = editors.contains(&id);
                        if nav.action(
                            ui,
                            "Allow overlay changes",
                            if allow { "On" } else { "Off" },
                        ) {
                            self.report(p.allow_settings(&id, !allow));
                        }
                        if let Some(b) = selected
                            && self.task.is_none()
                            && nav.action(ui, "Send selected build", "Send  ›")
                        {
                            let p = p.clone();
                            let to = id.clone();
                            let b = b.clone();
                            self.spawn(move || Ok((peers::send(&p, &to, &b)?, None)));
                        }
                    }
                    if nav.action(ui, "Disconnect Hades II", "Disconnect") {
                        self.report(p.set(&id, Access::Forget));
                    }
                } else if nav.action(ui, "Share & follow Hades II", "Enable  ›") {
                    self.report(p.enable_trusted(&id));
                }
            });
        }
        note(
            ui,
            "Enable sharing on both devices. Buddy syncs one game at a time.",
        );
        group(ui, "Pair a device");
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
            if nav.action(ui, "Create code", "New code  ›") {
                let p = p.clone();
                self.spawn(move || {
                    let i = peers::invite(&p)?;
                    Ok(("Waiting for approval".into(), Some(i)))
                });
            }
            nav.pair_field(ui, &mut self.code);
            ui.add_enabled_ui(!self.code.trim().is_empty(), |ui| {
                if nav.action(ui, "Pair with device", "Pair  ›") {
                    let p = p.clone();
                    let s = self.code.clone();
                    self.spawn(move || Ok((peers::connect(p, s)?, None)));
                }
            });
        });
        if let Ok(id) = p.id() {
            nav.identity(ui, &self.local_name, &id);
        }
    }
    fn scan(&mut self) {
        if self
            .last
            .is_some_and(|t| t.elapsed() < Duration::from_secs(2))
        {
            return;
        }
        self.last = Some(Instant::now());
        if let Ok(root) = paths::data() {
            self.scan_library(&root);
        }
    }
    fn scan_library(&mut self, root: &std::path::Path) {
        let lib = recordings::library(root);
        let mut folders = Vec::new();
        if !self.remote() {
            folders.push((self.local_name.clone(), lib.originals.clone()));
        }
        for d in &self.devices {
            if d.following
                && (self.host == Host::All || matches!(&self.host,Host::Peer(id) if *id == d.id))
            {
                let peer = lib.cache.join(&d.id);
                if !lib.cache.is_symlink() && !peer.is_symlink() {
                    folders.push((d.label.clone(), peer.join("recordings")));
                }
            }
        }
        let mut entries = Vec::new();
        for (label, dir) in folders {
            if dir.is_symlink() {
                continue;
            }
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
                            self.titles
                                .entry(path.clone())
                                .or_insert_with(|| title(&path).unwrap_or_else(|| n[6..12].into()))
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
        let visible: std::collections::HashSet<_> = entries.iter().map(|e| &e.1).collect();
        self.titles.retain(|p, _| visible.contains(p));
        self.entries = entries;
        let previous = self.active.clone();
        if let Some(path) = &self.active {
            let archive = path.with_extension("archive");
            if self.entries.iter().any(|e| e.1 == archive) {
                self.active = Some(archive);
            }
        }
        if !self.save_history
            && (!self.pinned
                || !self
                    .entries
                    .iter()
                    .any(|e| Some(&e.1) == self.active.as_ref()))
        {
            self.active = self.entries.first().map(|e| e.1.clone());
            self.pinned = false;
        }
        if self.active != previous {
            if previous
                .as_ref()
                .is_some_and(|p| Some(&p.with_extension("archive")) == self.active.as_ref())
            {
                self.stamp = None;
                return;
            }
            self.restore_marks();
            self.cursor = None;
            self.stamp = None;
            self.frames.clear();
        }
    }
    pub fn source(
        &mut self,
        ui: &mut Ui,
        screen: &mut usize,
        current: Option<&Night>,
    ) -> Option<Night> {
        self.scan();
        ui.ctx().request_repaint_after(Duration::from_secs(1));
        let remote = self.remote();
        if remote && self.entries.is_empty() {
            let Some(d) = self.current() else {
                ui.label("Device unavailable. Choose another device or manage connections.");
                return None;
            };
            ui.label(RichText::new(&d.label).font(heading(26.)).color(GOLD));
            if d.following {
                ui.label("Waiting for Hades II recordings. Enable sharing on the other device and keep Buddy open on both.");
                ui.label("Buddy can sync one game at a time.");
            } else if d.trusted {
                ui.label("This device is trusted by Buddy. Share your Hades II recordings and follow this device? Enable sharing on both devices.");
                if ui.button("Share & follow Hades II").clicked()
                    && let Some(p) = &self.peer
                {
                    self.report(p.enable_trusted(&d.id));
                }
                ui.label(&self.notice);
            } else {
                ui.label("Sharing only. Pair in Settings to follow this device.");
            }
            return None;
        }
        let title = self
            .entries
            .iter()
            .find(|e| Some(&e.1) == self.active.as_ref())
            .map_or(
                if self.save_history {
                    "Game save history"
                } else {
                    "Buddy recordings"
                },
                |e| e.0.as_str(),
            );
        let mut selected = None;
        ComboBox::from_id_salt("Source")
            .selected_text(title)
            .width(ui.available_width().min(480.))
            .show_ui(ui, |ui| {
                if ui
                    .selectable_label(!self.pinned, "Latest recording")
                    .clicked()
                {
                    selected = Some((self.entries.first().map(|e| e.1.clone()), false));
                }
                for (name, path, _) in &self.entries {
                    if ui
                        .selectable_label(self.pinned && self.active.as_ref() == Some(path), name)
                        .clicked()
                    {
                        selected = Some((Some(path.clone()), true));
                    }
                }
                if !remote {
                    ui.separator();
                    if ui
                        .selectable_label(self.save_history, "Game save history")
                        .clicked()
                    {
                        selected = Some((None, true));
                    }
                }
            });
        if let Some((path, pinned)) = selected {
            self.select(path, pinned);
            *screen = 0;
        }
        if self.active.is_none() && !self.save_history {
            ui.label("No Buddy recordings yet. Launch Hades II with the Bridge to record your next night.");
        }
        let active = self.active.clone()?;
        let Some((_, _, stamp)) = self.entries.iter().find(|e| e.1 == active) else {
            ui.label("Recording unavailable.");
            return None;
        };
        if Some(*stamp) != self.stamp {
            let Ok(rows) = fs::File::open(&active)
                .map_err(anyhow::Error::from)
                .and_then(|f| recordings::read(&f))
            else {
                ui.label("Waiting for a complete checkpoint.");
                return None;
            };
            self.frames = rows;
            self.stamp = Some(*stamp);
            if self.cursor.is_none() {
                self.transport.jump = true;
                *screen = self.frames.last()?.screens.len().saturating_sub(1);
            }
        }
        if self.frames.is_empty() {
            ui.label("Waiting for a complete checkpoint.");
            return None;
        }
        let i = self.timeline(ui, screen);
        let n = self.frames.get(i)?;
        // An older recorder can omit fields present in the same local checkpoint.
        if self.cursor.is_none()
            && active.extension().is_some_and(|x| x == "jsonl")
            && paths::data().is_ok_and(|root| {
                active.parent() == Some(recordings::library(&root).originals.as_path())
            })
            && let Some(live) = current.filter(|live| matching_checkpoint(n, live))
        {
            return Some(live.clone());
        }
        Some(n.clone())
    }
}

fn title(path: &std::path::Path) -> Option<String> {
    use std::io::{BufRead, Read};
    let mut row = Vec::new();
    std::io::BufReader::new(fs::File::open(path).ok()?)
        .take(256 << 10)
        .read_until(b'\n', &mut row)
        .ok()?;
    let n: Night = serde_json::from_slice(&row).ok()?;
    let weapon = if n.aspect.is_empty() {
        crate::plans::weapon(&n.weapon)
    } else {
        crate::plans::aspect(&n.aspect)
    };
    let start = n
        .seconds
        .map_or(String::new(), |s| format!(" · {}:{:02}", s / 60, s % 60));
    Some(format!("#{} · {}{}", n.number, weapon, start))
}

fn matching_checkpoint(row: &Night, save: &Night) -> bool {
    row.number == save.number
        && row.revision == save.revision
        && !row.weapon.is_empty()
        && row.weapon == save.weapon
        && row.seconds.is_some()
        && row.seconds == save.seconds
        && row.depth.is_some()
        && row.depth == save.depth
        && row.route == save.route
        && row.outcome == "Checkpoint"
        && row.outcome == save.outcome
        && row.screens == save.screens
        && (row.aspect.is_empty() || row.aspect == save.aspect)
}
#[cfg(test)]
mod tests;
