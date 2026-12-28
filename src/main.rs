mod advisor;
mod bridge;
mod builds;
mod collector;
mod combat;
mod fonts;
#[cfg(target_os = "linux")]
mod hud;
mod icons;
mod live;
#[cfg(target_os = "macos")]
mod mac_hud;
mod model;
#[cfg(target_os = "macos")]
mod native;
mod paths;
mod peers;
mod plans;
mod recordings;
mod replay;
mod save;
mod ui;
use anyhow::{Context, Result, bail};
use std::{
    env,
    io::{self, Write},
    time::Duration,
};

fn main() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    match args.first().and_then(|a| a.to_str()) {
        Some("--import") => {
            icons::cache::init_catalog();
            let mut book = builds::Book::load()?;
            let b = builds::import(
                args.get(1)
                    .and_then(|s| s.to_str())
                    .context("pass a share URL or build JSON")?,
                0,
            )?;
            book.active = Some(book.builds.len());
            book.builds.push(b);
            book.save()?;
            println!("Saved and selected. Reopen Hades II in Buddy to load it.");
        }
        Some("--buddy-network-v1") => peers::host()?,
        Some("--peers") => peers::command(&args[1..])?,
        Some("play" | "--play") if args.get(1).is_some_and(|s| s == "--") => {
            let command = args.get(2).context("missing game command")?;
            let path = std::path::PathBuf::from(command);
            #[cfg(target_os = "macos")]
            let path = if path.ends_with("Hades II.app") && path.is_dir() {
                path.join("Contents/MacOS/Hades II")
            } else {
                path
            };
            #[cfg(target_os = "macos")]
            let (tx, rx) = std::sync::mpsc::sync_channel(32);
            #[cfg(target_os = "macos")]
            let (game, session) = native::spawn(&path, &args[3..], tx)?;
            #[cfg(not(target_os = "macos"))]
            let game = std::process::Command::new(path).args(&args[3..]).spawn()?;
            let feed = collector::Feed::default();
            #[cfg(target_os = "macos")]
            let recorder = peers::watch(false, feed.clone(), Some(rx));
            #[cfg(not(target_os = "macos"))]
            let recorder = peers::background(false, feed.clone());
            #[cfg(target_os = "macos")]
            let status = mac_hud::wait(game, feed, session.is_some())?;
            #[cfg(not(target_os = "macos"))]
            let mut game = game;
            #[cfg(target_os = "linux")]
            if std::env::var_os("HADES2_HEADLESS").is_none() {
                hud::start(feed);
            }
            #[cfg(not(target_os = "macos"))]
            let status = game.wait()?;
            drop(recorder);
            anyhow::ensure!(status.success(), "game exited with {status}");
        }
        #[cfg(target_os = "macos")]
        Some("--hud-preview") => mac_hud::preview()?,
        Some("--bridge") => {
            icons::cache::init_catalog();
            let _recorder = (!args.iter().any(|a| a == "--once"))
                .then(|| peers::background(false, Default::default()));
            bridge::serve(&args[1..])?
        }
        Some("--buddy-plugin-ui") => ui::serve()?,
        Some("--buddy-plugin-info") => println!(
            "{}",
            serde_json::json!({"id":"hades2","version":env!("CARGO_PKG_VERSION"),"api":buddy_plugin_api::PROTOCOL})
        ),
        Some("--cache-art") => icons::cache::install(None)?,
        Some("--import-art") => {
            icons::cache::install(Some(args.get(1).context("pass the cache file")?.as_ref()))?
        }
        Some("--check-art") => {
            let (traits, art, source) = icons::cache::resolve()?;
            println!(
                "{source} · {} traits · {} icons · Heaven Strike {:?}",
                traits.len(),
                art.len(),
                art.get("ZeusWeaponBoon").map(|img| img.size)
            );
        }
        Some("--inspect" | "--export") => {
            let p = if let Some(path) = args.get(1) {
                collector::load(path.as_ref())?
            } else {
                collector::Watch::default()
                    .poll()?
                    .context("no checkpoint")?
                    .1
            };
            let mut out = io::stdout().lock();
            if args[0] == "--export" {
                serde_json::to_writer(&mut out, &p)?
            } else {
                writeln!(out, "{}", collector::summary(&p))?
            }
        }
        Some("--replay") => {
            anyhow::ensure!(
                args.len() > 1,
                "--replay needs one or more run-record files"
            );
            let mut audit = replay::Audit::default();
            for path in &args[1..] {
                audit.add(path.as_ref())?
            }
            serde_json::to_writer_pretty(io::stdout().lock(), &audit)?;
        }
        Some("--plans") => {
            for p in plans::PLANS {
                println!(
                    "{} · {} · {} / {}\n{}",
                    p.key,
                    p.name,
                    plans::weapon(p.weapon),
                    plans::aspect(p.aspect),
                    p.play
                )
            }
        }
        Some("--advise") => {
            use std::io::Read;
            let reader: Box<dyn Read> = if let Some(path) = args.get(1) {
                Box::new(std::fs::File::open(path)?)
            } else {
                Box::new(io::stdin())
            };
            let d: advisor::Decision = serde_json::from_reader(reader.take(256 * 1024))?;
            serde_json::to_writer(io::stdout().lock(), &d.rank()?)?
        }
        Some("--watch") => {
            let mut watch = collector::Watch::default();
            let dir = paths::data()?;
            if let Ok(peer) = peers::replica() {
                peers::worker(&peer);
            }
            let mut rec = recordings::Recorder::open(&dir)?;
            let mut error = String::new();
            loop {
                match watch.poll() {
                    Ok(Some((slot, p))) => {
                        rec.observe(slot, &p)?;
                        collector::persist(&p, &dir, slot)?;
                        println!("Profile {slot} · {}", collector::summary(&p));
                        error.clear()
                    }
                    Err(e) if e.to_string() != error => {
                        error = e.to_string();
                        eprintln!("{error}")
                    }
                    _ => (),
                }
                std::thread::sleep(Duration::from_secs(2));
            }
        }
        _ => bail!("Use --inspect [PROFILE], --export [PROFILE] or --watch"),
    }
    Ok(())
}
