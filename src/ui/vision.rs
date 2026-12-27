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
        let mut child = Command::new(helper)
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
        self.status = format!(
            "Watching for Hades II · {} · {} marked boons and upgrades",
            name, count
        );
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
            vision.status=match exit.code(){
 Some(77)=>"Screen Recording permission is needed. Enable it in macOS Privacy & Security, then restart the overlay.".into(),
 _=>format!("Overlay stopped ({exit})")
 };
        }
        ui.add_space(12.);
        ui.label(
            RichText::new("Live choices · experimental")
                .font(super::heading(22.))
                .color(super::MINT),
        );
        ui.label("The Mac helper reads English boon and Hammer titles from the foreground Hades II window using Screen Recording permission. No images are saved or uploaded.");
        ui.label("Start with your planned loadout. Mark held boons in Builds and restart the overlay after a change. It cannot verify blocked rows or hidden rewards.");
        if vision.child.is_none() {
            if ui
                .button(format!(
                    "Start overlay · {}",
                    self.editor
                        .book
                        .selected()
                        .map_or(PLANS[self.plan].name, |b| &b.name)
                ))
                .clicked()
                && let Err(e) = vision.start(
                    self.plan,
                    self.held.clone(),
                    self.editor.book.selected().cloned(),
                )
            {
                vision.status = e.to_string()
            }
        } else if ui.button("Stop overlay").clicked() {
            vision.stop()
        }
        if !vision.status.is_empty() {
            ui.label(&vision.status);
        }
    }
}
