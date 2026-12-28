//! Cumulative game counters. Never interpret an absent counter as a zero reading.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

pub type Counts = BTreeMap<String, f64>;
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Combat {
    pub dealt: Counts,
    pub incoming: Option<Counts>,
    pub attackers: Option<Counts>,
    pub fired: Option<Counts>,
    pub taken: Option<f64>,
    pub max_mana: Option<u32>,
    pub mana: Option<u32>,
    pub armor: Option<u32>,
}

fn key(k: &str) -> bool {
    (1..=100).contains(&k.len()) && k.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
}
fn valid(map: &Counts) -> bool {
    map.len() <= 128 && map.iter().all(|(k, n)| key(k) && (0.0..=1e12).contains(n))
}

impl Combat {
    pub fn valid(&self) -> bool {
        valid(&self.dealt)
            && [&self.incoming, &self.attackers, &self.fired]
                .into_iter()
                .flatten()
                .all(valid)
            && self.taken.is_none_or(|n| (0.0..=1e12).contains(&n))
    }
    pub fn total(&self) -> f64 {
        self.dealt.values().sum()
    }

    pub fn checkpoint(run: &Value) -> Option<Self> {
        let read = |name: &str| -> Option<Counts> {
            let v = run[name].as_object()?;
            if v.len() > 128 {
                return None;
            }
            v.iter()
                .map(|(k, n)| Some((k.clone(), n.as_f64()?)))
                .collect()
        };
        let stat = |name: &str| {
            run["Hero"][name]
                .as_f64()
                .filter(|v| (0.0..=1e7).contains(v))
                .map(|n| n as u32)
        };
        let c = Self {
            dealt: read("DamageDealtByHeroRecord")?,
            incoming: read("DamageDealtByEnemiesRecord"),
            attackers: read("DamageTakenFromRecord"),
            fired: read("WeaponsFiredRecord"),
            taken: run["TotalDamageTaken"].as_f64(),
            max_mana: stat("MaxMana"),
            mana: stat("Mana"),
            armor: stat("HealthBuffer"),
        };
        c.valid().then_some(c)
    }
    // Counters on the Lua wire are in tenths, including fractional finishing blows.
    pub fn parse(raw: &str) -> Option<Self> {
        fn map(s: &str) -> Option<Counts> {
            let mut out = Counts::new();
            if s == "z" {
                return Some(out);
            }
            let mut pairs = s.split('/');
            while let Some(k) = pairs.next() {
                let n = pairs.next()?.parse::<u64>().ok()? as f64 / 10.;
                if out.len() >= 128 || !key(k) || out.insert(k.into(), n).is_some() {
                    return None;
                }
            }
            Some(out)
        }
        let mut f = raw.strip_prefix("c2,")?.split(',');
        let c = Self {
            dealt: map(f.next()?)?,
            incoming: map(f.next()?),
            attackers: map(f.next()?),
            fired: map(f.next()?),
            taken: f.next()?.parse::<u64>().ok().map(|v| v as f64 / 10.),
            max_mana: f.next()?.parse().ok(),
            mana: f.next()?.parse().ok(),
            armor: f.next()?.parse().ok(),
        };
        (f.next().is_none() && c.valid()).then_some(c)
    }
}

#[cfg(any(target_os = "macos", test))]
#[derive(Default)]
pub struct Window {
    rooms: std::collections::VecDeque<(u32, u32, u32, Counts)>,
}
#[cfg(any(target_os = "macos", test))]
impl Window {
    // Use the entry counters from at most two rooms back, never a later save.
    pub fn recent(&mut self, night: u32, depth: u32, time: u32, c: &Combat) -> Option<Counts> {
        if self.rooms.back().is_some_and(|(n, d, t, _)| {
            *n != night || depth < *d || time < *t || depth > d.saturating_add(1)
        }) || self.rooms.iter().any(|(_, _, _, base)| {
            base.iter()
                .any(|(k, v)| c.dealt.get(k).is_none_or(|now| now < v))
        }) {
            self.rooms.clear();
        }
        if self.rooms.back().is_none_or(|(_, d, _, _)| *d != depth) {
            self.rooms.push_back((night, depth, time, c.dealt.clone()));
            if self.rooms.len() > 3 {
                self.rooms.pop_front();
            }
        }
        self.rooms.back_mut()?.2 = time;
        let base = &self.rooms.front()?.3;
        let diff: Counts = c
            .dealt
            .iter()
            .map(|(k, v)| (k.clone(), v - base.get(k).copied().unwrap_or_default()))
            .collect();
        (diff.values().sum::<f64>() >= 500.).then_some(diff)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_counters_and_resumes() {
        let mut c =
            Combat::parse("c2,ProjectileTorchGhost/15005,z,,WeaponTorch/60,280,80,40,5").unwrap();
        assert_eq!(c.total(), 1500.5);
        assert!(c.attackers.is_none());
        assert_eq!(c.taken, Some(28.));
        assert!(Combat::parse("c2,X/10/X/20,,,,,,,").is_none());
        let mut w = Window::default();
        assert_eq!(w.recent(4, 3, 40, &c), None);
        c.dealt.insert("ProjectileTorchOrbit".into(), 700.);
        assert_eq!(w.recent(4, 4, 50, &c).unwrap()["ProjectileTorchGhost"], 0.);
        assert!(w.recent(4, 1, 2, &c).is_none());
        assert!(w.recent(5, 1, 1, &c).is_none());
    }
}
