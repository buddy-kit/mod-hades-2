use super::App;
use crate::{plans::PLANS, recognize::Reader};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};

use anyhow::{Context, Result};
use egui::{RichText, Ui};

#[derive(Default)]
pub(super) struct Vision {
    child: Option<Child>,
    status: String,
}
impl Drop for Vision {
    fn drop(&mut self) {
        self.stop()
    }
}
impl Vision {
    fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        self.status.clear();
    }
    fn start(
        &mut self,
        plan: usize,
        held: Vec<String>,
        custom: Option<crate::builds::Build>,
    ) -> Result<()> {
        self.stop();
        let helper = std::env::current_exe()?.with_file_name("hades2-vision");
        let mut command = Command::new(helper);
        command.env_remove("HADES2_P22_FONT");
        if let Some(font) = crate::fonts::body() {
            command.env("HADES2_P22_FONT", &font.path);
        }
        let mut child = command
            .arg("--observe")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .context("Install the full Mac test package")?;
        let mut sink = child.stdin.take().context("no helper input")?;
        let source = child.stdout.take().context("no helper output")?;
        let count = held.len();
        let key = PLANS[plan].key;
        let name = custom
            .as_ref()
            .map_or(PLANS[plan].name, |b| &b.name)
            .to_owned();
        std::thread::spawn(move || {
            let mut reader = Reader::new();
            for line in BufReader::new(source).lines() {
                let Ok(line) = line else { break };
                if line.len() > 65536 {
                    break;
                }
                let Ok(lines) = serde_json::from_str::<Vec<String>>(&line) else {
                    break;
                };
                let remote = crate::peers::incoming().filter(|b| b.aspect == PLANS[plan].aspect);
                let advice = reader.custom(&lines, key, &held, remote.as_ref().or(custom.as_ref()));
                if serde_json::to_writer(&mut sink, &advice).is_err()
                    || sink.write_all(b"\n").is_err()
                    || sink.flush().is_err()
                {
                    break;
                }
            }
        });
        self.status = format!("{name}   ·   {count} marked");
        self.child = Some(child);
        Ok(())
    }
}
impl App {
    pub(super) fn overlay(&mut self, ui: &mut Ui) {
        let vision = &mut self.vision;
        if let Some(child) = &mut vision.child
            && let Ok(Some(exit)) = child.try_wait()
        {
            vision.child = None;
            vision.status = match exit.code() {
                Some(77) => {
                    "Allow Screen Recording in macOS Privacy & Security, then restart the overlay."
                        .into()
                }
                _ => format!("Overlay stopped ({exit})"),
            };
        }
        let build = self.editor.book.selected();
        let name = build.map_or(PLANS[self.plan].name, |b| &b.name);
        let running = vision.child.is_some();
        let loadout = if running {
            vision.status.clone()
        } else {
            format!("{}   ·   {} marked", name, self.held.len())
        };
        ui.label(
            RichText::new(loadout)
                .font(super::heading(18.))
                .color(super::IVORY),
        );
        if running {
            if self.settings.action(ui, "Stop overlay", "Running") {
                vision.stop();
            }
        } else if self.settings.action(ui, "Start overlay", "Off  ›")
            && let Err(e) = vision.start(self.plan, self.held.clone(), build.cloned())
        {
            vision.status = e.to_string();
        }
        if vision.child.is_none() && !vision.status.is_empty() {
            ui.colored_label(super::GOLD, &vision.status);
        }
        super::settings::note(
            ui,
            "Experimental · Reads English boon and Hammer menus when Hades II is in front. Mark held boons in Builds and restart the overlay after changes.",
        );
        super::settings::note(
            ui,
            "Requires Screen Recording access. Images stay on this Mac and are never saved.",
        );
    }
}
