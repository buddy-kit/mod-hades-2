use super::State;
use crate::{bridge, model::Night, plans::PLANS};
use anyhow::{Context, Result, ensure};
use std::io::BufRead;

pub enum Update {
    Clear,
    Frame(Box<Night>),
}

fn pair(value: &str) -> Option<[u32; 2]> {
    let (a, b) = value.split_once('/')?;
    Some([a.parse().ok()?, b.parse().ok()?])
}
fn parse(s: &str) -> Result<Update> {
    if matches!(s, "idle" | "ready" | "error") {
        return Ok(Update::Clear);
    }
    ensure!(
        s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_|,/".contains(&c)),
        "bad characters"
    );
    let mut fields = s.splitn(14, '|');
    let mut next = || fields.next().context("missing field");
    let number = next()?.parse()?;
    let room = next()?;
    let depth = next()?.parse()?;
    let seconds = next()?.parse().ok();
    let hp = next()?;
    let defiance = pair(next()?);
    let spent_total = next()?.parse().ok();
    let spent_here = next()?.parse().ok();
    let gold = next()?.parse().ok();
    let rolls = next()?.parse().ok();
    let picks = next()?.parse()?;
    let last_pick = next()?.into();
    let held = next()?;
    let raw = next()?;
    let (combat, offer) = match raw.split_once('|') {
        Some((stats, rest)) if stats.starts_with("c2,") => {
            (crate::combat::Combat::parse(stats), rest)
        }
        _ => (None, raw),
    };
    let mut traits: Vec<String> = held
        .split(',')
        .filter(|s| !s.is_empty())
        .map(String::from)
        .collect();
    traits.sort();
    traits.dedup();
    ensure!(
        number > 0 && !room.is_empty() && depth > 0 && traits.len() <= 512,
        "invalid room"
    );
    let plan = PLANS
        .iter()
        .find(|p| traits.iter().any(|id| id == p.aspect));
    let prompt = if offer == "none" {
        None
    } else {
        let (kind, rows) = offer.split_once('|').context("empty offer")?;
        let mut p = bridge::parse(&format!("1|0|{kind}|{hp}|{held}|{rows}"))?.0;
        if p.decision.kind == crate::advisor::Kind::Door {
            p.decision.gold = gold
        }
        Some(p)
    };
    Ok(Update::Frame(Box::new(Night {
        combat,
        number,
        depth: Some(depth),
        seconds,
        health: pair(hp),
        defiance,
        spent_total,
        spent_here,
        traits,
        weapon: plan.map_or("", |p| p.weapon).into(),
        aspect: plan.map_or("", |p| p.aspect).into(),
        outcome: "Observed".into(),
        live: Some(State {
            room: room.into(),
            gold,
            rolls,
            picks,
            last_pick,
            prompt,
        }),
        ..Default::default()
    })))
}

// Never accumulate a game log or wait on a slow consumer.
pub fn drain(mut input: impl BufRead, mut emit: impl FnMut(Update)) {
    let mut line = Vec::new();
    let mut discard = false;
    while let Ok(buf) = input.fill_buf() {
        if buf.is_empty() {
            break;
        }
        let n = buf
            .iter()
            .position(|&b| b == b'\n')
            .map_or(buf.len(), |i| i + 1);
        discard |= line.len() + n > 16384;
        if !discard {
            line.extend_from_slice(&buf[..n]);
        }
        if buf[n - 1] == b'\n' {
            if let Some(raw) = line.strip_prefix(b"BUDDY2|") {
                let s = std::str::from_utf8(raw).unwrap_or_default().trim_end();
                emit(parse(s).unwrap_or(Update::Clear));
            }
            line.clear();
            discard = false;
        }
        input.consume(n);
    }
}

#[test]
fn bounded_stream_preserves_order_and_handles_unknown_aspects() {
    let base =
        "BUDDY2|278|F_Combat01|6|80|26/85|1/3|2|2|115|2|1|ZeusWeaponBoon|TorchDetonateAspect|";
    let rows = format!(
        "{}\n{base}door|RoomMoneyDrop,,,0,|TrialUpgrade,,,1,27|WeaponUpgrade,,,0,\r\n{base}bad\nBUDDY2|idle\n{base}none",
        "x".repeat(20000)
    );
    let mut updates = vec![];
    drain(std::io::BufReader::with_capacity(3, rows.as_bytes()), |x| {
        updates.push(x)
    });
    let [Update::Frame(n), Update::Clear, Update::Clear] = updates.as_mut_slice() else {
        panic!()
    };
    assert_eq!(n.spent_here, Some(2));
    let p = n.live.as_mut().unwrap().prompt.as_mut().unwrap();
    p.evaluate(None, None, None, None);
    assert_eq!(p.best.as_ref().unwrap().index, 2);
    assert_eq!(p.detail(1), "27 HP  ·  Locked");
    assert_eq!(p.title(), "Exits");
    let Update::Frame(n)=parse("1|F_Opening01|1|0|30/30|0/||0|0|0|0||DummyWeaponStaff,VanillaState|boon|DemeterWeaponBoon,Common,,0|DemeterSpecialBoon,Common,,0|DemeterManaBoon,Common,,0").unwrap() else { panic!() };
    assert_eq!(n.live.unwrap().prompt.unwrap().decision.options.len(), 3);
}

#[test]
fn menu_capture_keeps_combat_as_of_offer() {
    let base = "278|F_Combat02|5|81|25/90|0/3|3|1|50|0|2|ZeusWeaponBoon|TorchDetonateAspect,ZeusWeaponBoon|";
    let rows = "boon|ManaToHealthBoon,Common,,0|ZeusSprintBoon,Rare,,0";
    for (stats, expected) in [
        (
            "c2,ProjectileTorchGhost/8215,,,WeaponTorch/60,120,110,30,0|",
            true,
        ),
        ("c2,broken|", false),
        ("", false),
    ] {
        let Update::Frame(mut n) = parse(&format!("{base}{stats}{rows}")).unwrap() else {
            panic!()
        };
        let p = n.live.as_mut().unwrap().prompt.as_mut().unwrap();
        p.evaluate(None, n.defiance, n.combat.as_ref(), None);
        assert_eq!(n.combat.is_some(), expected);
        assert_eq!(p.best.is_some(), expected);
        assert_eq!(p.decision.options.len(), 2);
    }
}
