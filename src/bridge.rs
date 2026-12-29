//! Local, profile-scoped file exchange with the optional SteamOS observer.
use crate::{
    advisor::{Decision, Kind},
    model::Offer,
    plans::PLANS,
};
use anyhow::{Context, Result, bail, ensure};
use std::{
    fs,
    io::{Read, Write},
    path::Path,
    process::Command,
    time::{Duration, Instant},
};

pub fn parse(line: &str) -> Result<(crate::live::Prompt, Option<crate::combat::Combat>)> {
    let mut fields = line.split('|');
    ensure!(fields.next() == Some("1"), "unknown wire version");
    let _revision = fields.next().context("missing revision")?.parse::<u64>()?;
    let kind = match fields.next() {
        Some("door") => Kind::Door,
        Some("shop") => Kind::Shop,
        Some("hammer") => Kind::Hammer,
        Some("boon") => Kind::Boon,
        Some("pom") => Kind::Pom,
        _ => bail!("unknown decision type"),
    };
    let health = fields
        .next()
        .and_then(|h| h.split_once('/'))
        .and_then(|(a, b)| Some([a.parse().ok()?, b.parse().ok()?]));
    let held: Vec<String> = fields
        .next()
        .context("no traits")?
        .split(',')
        .filter(|k| !k.is_empty())
        .map(String::from)
        .collect();
    let mut matches = PLANS.iter().filter(|p| held.iter().any(|k| k == p.aspect));
    let p = matches.next();
    ensure!(matches.next().is_none(), "ambiguous aspect");
    let mut options = Vec::new();
    let mut prices = Vec::new();
    let mut health_costs = Vec::new();
    let mut gold = None;
    let mut reroll = None;
    let mut combat = None;
    let mut lives = None;
    for row in fields {
        if row.starts_with("c2,") {
            combat = crate::combat::Combat::parse(row);
            continue;
        }
        let mut details = std::collections::BTreeMap::new();
        let row = if let Some((base, meta)) = row.split_once(",info/") {
            let mut fields = meta.split('/');
            while let Some(k) = fields.next() {
                let v = fields.next().context("missing card value")?;
                ensure!(
                    details.len() < 24 && details.insert(k.to_owned(), v.to_owned()).is_none(),
                    "bad metadata"
                );
            }
            base
        } else {
            row
        };
        let values: Vec<_> = row.split(',').collect();
        match values.as_slice() {
            ["lives", left, max] if lives.is_none() => {
                lives = Some([left.parse()?, max.parse()?]);
                continue;
            }
            ["gold", n] if matches!(kind, Kind::Shop | Kind::Door) && gold.is_none() => {
                gold = Some(n.parse()?);
                continue;
            }
            ["roll", n, c] if kind == Kind::Boon && reroll.is_none() => {
                reroll = Some((n.parse()?, c.parse()?));
                continue;
            }
            _ => (),
        }
        let count = if kind == Kind::Shop || (kind == Kind::Door && values.len() == 5) {
            5
        } else {
            4
        };
        ensure!(
            (values.len() == count
                || (matches!(kind, Kind::Boon | Kind::Hammer) && values.len() == 5))
                && matches!(values[3], "0" | "1"),
            "bad offer"
        );
        ensure!(
            !values[0].is_empty() && options.len() < 32,
            "invalid options"
        );
        if kind == Kind::Door {
            health_costs.push(
                values
                    .get(4)
                    .filter(|s| !s.is_empty())
                    .map(|s| s.parse())
                    .transpose()?,
            );
        }
        if kind == Kind::Shop {
            prices.push(values[4].parse()?);
        }
        options.push(Offer {
            details,
            bonus_permille: if matches!(kind, Kind::Boon | Kind::Hammer) {
                values
                    .get(4)
                    .and_then(|v| v.parse().ok())
                    .filter(|&v| v > 0 && v <= 9000)
            } else {
                None
            },
            id: values[0].into(),
            rarity: values[1].into(),
            replaces: (!values[2].is_empty()).then(|| values[2].to_owned()),
            blocked: values[3] == "1",
            chosen: None,
        });
    }
    let origination = held.iter().any(|s| s == "EffectVulnerabilityMetaUpgrade");
    let d = Decision {
        plan: p.map_or("", |p| p.key).into(),
        kind,
        health,
        gold,
        prices,
        origination,
        held,
        options,
        ..Default::default()
    };
    ensure!(
        !d.options.is_empty() && d.held.len() <= 512 && d.options.iter().all(Offer::valid_details),
        "invalid decision"
    );
    Ok((
        crate::live::Prompt {
            decision: d,
            reroll,
            health_costs,
            lives,
            ..Default::default()
        },
        combat,
    ))
}
#[cfg(test)]
fn response(line: &str) -> Result<String> {
    reply(line, None)
}
fn reply(line: &str, feed: Option<&crate::collector::Feed>) -> Result<String> {
    let (mut prompt, combat) = parse(line)?;
    prompt.decision.selected()?;
    if let Some(feed) = feed
        && let Ok(snapshot) = feed.lock()
        && let Some((at, n)) = &snapshot.stream
        && at.elapsed() < Duration::from_secs(2)
        && let Some(p) = n.live.as_ref().and_then(|l| l.prompt.as_ref())
        && p.decision == prompt.decision
        && p.reroll == prompt.reroll
        && p.health_costs == prompt.health_costs
        && n.combat == combat
        && n.defiance == prompt.lives
    {
        return Ok(p.message());
    }
    prompt.evaluate(
        crate::peers::overlay().as_ref(),
        prompt.lives,
        combat.as_ref(),
        None,
    );
    Ok(prompt.message())
}
fn step(dir: &Path, tick: u64, feed: Option<&crate::collector::Feed>) -> Result<()> {
    let mut line = String::new();
    let file = fs::File::open(dir.join("buddy-offer-v1.txt"))?;
    ensure!(file.metadata()?.is_file(), "expected regular input");
    file.take(16385).read_to_string(&mut line)?;
    ensure!(
        line.len() <= 16384
            && line
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_|,/".contains(&b)),
        "invalid offer"
    );
    if line.is_empty() {
        return Ok(());
    }
    let message = reply(&line, feed).unwrap_or_default();
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    write!(tmp, "{line}\n{tick}\n{message}")?;
    tmp.persist(dir.join("buddy-hint-v1.txt"))?;
    Ok(())
}
pub fn serve(args: &[std::ffi::OsString]) -> Result<()> {
    let dir = Path::new(
        args.first()
            .context("provide BuddyKit-HadesBuddy plugins_data directory")?,
    );
    let mut child = match args.get(1) {
        None => None,
        Some(s) if s == "--once" => None,
        Some(s) if s == "--" => Some(
            Command::new(args.get(2).context("missing launch command")?)
                .args(&args[3..])
                .spawn()?,
        ),
        _ => bail!("expected --once or -- COMMAND"),
    };
    let result = run(dir, &mut child, args.get(1).is_some_and(|s| s == "--once"));
    if let Err(e) = &result
        && let Some(proc) = &mut child
    {
        eprintln!("Bridge unavailable: {e}");
        ensure!(proc.wait()?.success(), "game launch failed");
        return Ok(());
    }
    result
}
// Consume complete, newly written frames only. Never replay a previous launch.
fn frame(path: &Path, after: &mut std::time::SystemTime) -> Option<crate::live::Update> {
    let meta = path.symlink_metadata().ok()?;
    let time = meta.modified().ok()?;
    if time <= *after || !meta.is_file() || meta.len() > 16384 {
        return None;
    }
    let mut line = Vec::new();
    fs::File::open(path)
        .ok()?
        .take(16385)
        .read_to_end(&mut line)
        .ok()?;
    if line.len() != meta.len() as usize
        || !line.ends_with(b"\n")
        || line.iter().filter(|&&b| b == b'\n').count() != 1
    {
        return None;
    }
    let mut update = None;
    crate::live::drain(line.as_slice(), |v| update = Some(v));
    *after = time;
    update
}

fn run(dir: &Path, child: &mut Option<std::process::Child>, once: bool) -> Result<()> {
    ensure!(dir.is_dir(), "observer data directory missing");
    let lock = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(dir.join(".hades2-buddy.lock"))?;
    lock.try_lock()
        .context("another bridge owns this profile")?;
    if once {
        return step(dir, 1, None);
    }
    let mut stamp = std::time::SystemTime::now();
    let path = dir.join("buddy-frame-v1.txt");
    let feed = crate::collector::Feed::default();
    let (tx, rx) = std::sync::mpsc::sync_channel(32);
    let _worker = crate::peers::watch(false, feed.clone(), Some(rx));
    let mut previous = None;
    let mut last = Instant::now();
    let mut tick = 0;
    let input = dir.join("buddy-offer-v1.txt");
    let mut warned = false;
    let reveal = crate::paths::reveal_chaos();
    let mut renewed = None::<Instant>;
    loop {
        if renewed.is_none_or(|t| reveal && t.elapsed() >= Duration::from_secs(2)) {
            let time = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
            write!(tmp, "{}", if reveal { time } else { 0 })?;
            tmp.persist(dir.join("buddy-reveal-v1.txt"))?;
            renewed = Some(Instant::now());
        }
        let exit = child.as_mut().map(|p| p.try_wait()).transpose()?.flatten();
        if let Some(update) = frame(&path, &mut stamp) {
            let _ = tx.try_send(update);
        }
        if let Some(status) = exit {
            ensure!(status.success(), "game exited with {status}");
            return Ok(());
        }
        if let Ok(meta) = input.metadata()
            && meta.is_file()
            && meta.len() > 0
        {
            let changed = Some((meta.modified()?, meta.len()));
            if previous != changed || last.elapsed() >= Duration::from_millis(450) {
                tick += 1;
                if let Err(e) = step(dir, tick, Some(&feed)) {
                    if !warned {
                        eprintln!("Waiting for a complete offer: {e}");
                        warned = true
                    }
                } else {
                    previous = changed;
                    last = Instant::now();
                    warned = false
                }
            }
        }
        std::thread::sleep(Duration::from_millis(60));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn profile_ignores_stale_and_partial_writes() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("frame");
        let mut stamp = std::time::UNIX_EPOCH;
        let s = "BUDDY2|5|F_Combat04|2|70|100/100|1/2||0|170||0||TorchDetonateAspect|c2,WeaponTorch/1500,,,,,140,45,,,90|boon|ApolloWeaponBoon,,,0";
        fs::write(&path, s)?;
        assert!(frame(&path, &mut stamp).is_none());
        fs::write(&path, format!("{s}\n"))?;
        let Some(crate::live::Update::Frame(n)) = frame(&path, &mut stamp) else {
            panic!()
        };
        assert_eq!(n.combat.unwrap().available_mana, Some(90));
        assert!(n.live.unwrap().prompt.is_some());
        assert!(frame(&path, &mut stamp).is_none());
        Ok(())
    }
    #[test]
    fn relative_exit_locations_and_invalid_metadata() {
        let (p, _) =
            parse("1|2|door|70/80||A,,,0,,info/X/400/Y/500|B,,,0,15,info/X/900/Y/100/Revealed/1")
                .unwrap();
        assert!(p.row_detail(0, false).contains("Lower Left"));
        assert!(p.row_detail(1, false).contains("Upper Right"));
        assert!(p.row_detail(1, false).contains("15 HP"));
        assert!(parse("1|2|door|70/80||A,,,0,,info/X/0/X/2").is_err());
    }
    #[test]
    fn bridge_matches_only_explicit_aspect() {
        let line =
            "1|7|door|78/100|StaffSelfHitAspect,ApolloExCastBoon|StackUpgrade,,,0|ZeusUpgrade,,,0";
        assert!(response(line).unwrap().contains("Zeus"));
        assert!(
            response(&line.replace("ZeusUpgrade,,,0", "ZeusUpgrade,,,1"))
                .unwrap()
                .is_empty()
        );
        assert!(response(&line.replace("StaffSelfHitAspect", "ModdedAspect")).is_err());
        assert!(response(&line.replace("1|7", "2|7")).is_err());
    }
    #[test]
    fn atomic_reply_matches_request() {
        let t = tempfile::tempdir().unwrap();
        let line = "1|8|boon|0/0|DaggerHomingThrowAspect|HestiaSpecialBoon,Rare,,0|HestiaWeaponBoon,Common,,0";
        fs::write(t.path().join("buddy-offer-v1.txt"), line).unwrap();
        step(t.path(), 13, None).unwrap();
        let reply = fs::read_to_string(t.path().join("buddy-hint-v1.txt")).unwrap();
        assert!(reply.starts_with(&format!("{line}\n13\n")));
        assert!(reply.contains("Flame Flourish"));
    }
}
