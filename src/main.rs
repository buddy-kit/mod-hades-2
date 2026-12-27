mod collector;
mod model;
mod paths;
mod save;
use anyhow::{Context, Result, bail};
use std::{
    env,
    io::{self, Write},
    time::Duration,
};

fn main() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    match args.first().and_then(|a| a.to_str()) {
        Some("--buddy-plugin-info") => println!(
            "{}",
            serde_json::json!({"id":"hades2","version":env!("CARGO_PKG_VERSION"),"api":buddy_plugin_api::PROTOCOL})
        ),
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
        Some("--watch") => {
            let mut watch = collector::Watch::default();
            let dir = paths::data()?;
            let mut error = String::new();
            loop {
                match watch.poll() {
                    Ok(Some((slot, p))) => {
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
