//! Require a recognizable menu and consecutive matching observations.
use crate::{
    advisor::{Decision, Kind},
    model::Offer,
    plans::{PLANS, label},
};
use std::collections::BTreeMap;

fn normalized(line: &str) -> String {
    line.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}
#[derive(Default)]
pub struct Reader {
    names: BTreeMap<String, String>,
    last: Option<(Kind, Vec<String>)>,
}
impl Reader {
    pub fn new() -> Self {
        let mut names = BTreeMap::new();
        if let Some(entries) = crate::icons::CATALOG.get() {
            for (key, t) in entries {
                names.insert(normalized(&t.name), key.clone());
            }
        }
        let mut register = |id: &str| {
            names.insert(normalized(&label(id)), id.into());
        };
        for p in PLANS {
            for goal in p.goals {
                for id in goal.1 {
                    register(id)
                }
            }
            for id in p.hammers {
                register(id)
            }
            if let Some((id, _, _)) = p.duo {
                register(id)
            }
        }
        for god in [
            "Apollo",
            "Zeus",
            "Ares",
            "Hera",
            "Hestia",
            "Hephaestus",
            "Poseidon",
            "Aphrodite",
            "Demeter",
        ] {
            for suffix in [
                "WeaponBoon",
                "SpecialBoon",
                "ManaBoon",
                "CastBoon",
                "SprintBoon",
            ] {
                register(&format!("{god}{suffix}"))
            }
        }
        Self { names, last: None }
    }
    fn parse(&self, lines: &[String]) -> Option<(Kind, Vec<String>)> {
        let mut kind = None;
        let mut ids = Vec::new();
        for line in lines {
            let s = normalized(line);
            if [
                "exchange",
                "replace",
                "sacrifice",
                "blocked",
                "forfeit",
                "unavailable",
            ]
            .iter()
            .any(|k| s.contains(k))
            {
                return None;
            }
            if s.starts_with("boonsof") || s.starts_with("blessingsof") {
                kind = Some(Kind::Boon)
            }
            if s == "daedalushammer" {
                kind = Some(Kind::Hammer)
            }
            if let Some(id) = self.names.get(&s)
                && !ids.contains(id)
            {
                ids.push(id.clone())
            }
        }
        if !(2..=4).contains(&ids.len()) {
            return None;
        }
        Some((kind?, ids))
    }
    pub fn observe(&mut self, lines: &[String], plan: &str, held: &[String]) -> Option<String> {
        self.custom(lines, plan, held, None)
    }
    pub fn custom(
        &mut self,
        lines: &[String],
        plan: &str,
        held: &[String],
        custom: Option<&crate::builds::Build>,
    ) -> Option<String> {
        let screen = self.parse(lines);
        let stable = self.last == screen;
        self.last = screen;
        if !stable {
            return None;
        }
        let (kind, ids) = self.last.as_ref()?;
        let d = Decision {
            plan: plan.into(),
            kind: *kind,
            options: ids.iter().map(|k| Offer::new(k)).collect(),
            held: held.to_owned(),
            ..Default::default()
        };
        let a = crate::builds::run(d.selected().ok()?, custom, |p| d.rank_for(p)).ok()??;
        Some(format!("{}   ·   {}", a.title, a.reason))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalidate_on_reroll_or_close() {
        let mut r = Reader::new();
        let plan = "storm";
        let got = ["ApolloExCastBoon".to_owned()];
        let mut lines = ["BOONS OF ZEUS", "Ionic Gain", "HEAVEN STRIKE"].map(String::from);
        assert_eq!(r.observe(&lines, plan, &got), None);
        assert!(
            r.observe(&lines, plan, &got)
                .unwrap()
                .starts_with("Heaven Strike")
        );
        lines[2] = "Thunder Rush".into();
        assert_eq!(r.observe(&lines, plan, &got), None);
        assert!(
            r.observe(&lines, plan, &got)
                .unwrap()
                .starts_with("Thunder Rush")
        );
        assert_eq!(r.observe(&[], plan, &got), None);
    }
    #[test]
    fn no_header_or_replacement() {
        let r = Reader::new();
        for input in [
            ["Heaven Strike", "Storm Ring", ""],
            ["Boons of Zeus", "Heaven Strike", "Exchange"],
            ["Boons of Zeus", "Storm Ring", "Storm Ring"],
        ] {
            assert!(r.parse(&input.map(String::from)).is_none());
        }
    }
}
