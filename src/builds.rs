use crate::{
    icons::{CATALOG, GODS},
    paths,
    plans::{self, Goal, PLANS, Plan, goal_slot, god, label},
};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, fs, io::Write, path::Path};

#[derive(Default, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Build {
    pub name: String,
    pub aspect: String,
    pub boons: Vec<String>,
    #[serde(default)]
    pub hammers: Vec<String>,
}
#[derive(Default, Serialize, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Book {
    pub builds: Vec<Build>,
    pub active: Option<usize>,
}
impl Book {
    pub fn load() -> Result<Self> {
        Self::read(&paths::data()?.join("builds-v1.json"))
    }
    pub fn read(path: &Path) -> Result<Self> {
        if !path.try_exists()? {
            return Ok(Self::default());
        }
        ensure!(path.metadata()?.len() < 512 * 1024, "oversized book");
        let book: Self = serde_json::from_slice(&fs::read(path)?)?;
        book.validate()?;
        Ok(book)
    }
    fn validate(&self) -> Result<()> {
        ensure!(
            self.builds.len() <= 100 && self.active.is_none_or(|i| i < self.builds.len()),
            "invalid book"
        );
        for b in &self.builds {
            b.validate()?;
        }
        Ok(())
    }
    pub fn save(&self) -> Result<()> {
        let root = paths::data()?;
        fs::create_dir_all(&root)?;
        self.write(&root.join("builds-v1.json"))
    }
    fn write(&self, file: &Path) -> Result<()> {
        self.validate()?;
        let mut tmp = tempfile::NamedTempFile::new_in(file.parent().context("missing parent")?)?;
        serde_json::to_writer_pretty(&mut tmp, self)?;
        tmp.flush()?;
        tmp.persist(file)?;
        Ok(())
    }
    pub fn selected(&self) -> Option<&Build> {
        self.builds.get(self.active?)
    }
}
pub fn options() -> BTreeSet<String> {
    let mut ids = BTreeSet::new();
    for g in GODS {
        if g != "Hermes" {
            for end in [
                "WeaponBoon",
                "SpecialBoon",
                "CastBoon",
                "SprintBoon",
                "ManaBoon",
            ] {
                ids.insert(format!("{g}{end}"));
            }
        }
    }
    for p in PLANS {
        for g in p.goals {
            ids.extend(
                g.1.iter()
                    .filter(|id| god(id).is_some())
                    .map(|s| s.to_string()),
            );
        }
    }
    if let Some(c) = CATALOG.get() {
        ids.extend(
            c.iter()
                .filter(|(id, t)| GODS.contains(&t.source) && id.ends_with("Boon"))
                .map(|(id, _)| id.clone()),
        );
    }
    ids
}
pub fn hammers(p: &Plan) -> Vec<String> {
    let mut items = BTreeSet::new();
    for plan in PLANS.iter().filter(|plan| plan.weapon == p.weapon) {
        items.extend(plan.hammers.iter().map(|id| id.to_string()));
    }
    if let Some(c) = CATALOG.get() {
        let prefix = match p.weapon {
            "WeaponStaffSwing" => "Staff",
            "WeaponDagger" => "Dagger",
            "WeaponAxe" => "Axe",
            "WeaponLob" => "Lob",
            "WeaponSuit" => "Suit",
            _ => "Torch",
        };
        items.extend(
            c.iter()
                .filter(|(_, t)| t.source == prefix)
                .map(|(id, _)| id.clone()),
        );
    }
    items.into_iter().collect()
}
pub fn run<T>(plan: &Plan, custom: Option<&Build>, f: impl FnOnce(&Plan) -> T) -> T {
    let Some(b) = custom.filter(|b| b.aspect == plan.aspect && !b.boons.is_empty()) else {
        return f(plan);
    };
    let ids: Vec<_> = b.boons.iter().map(|id| [id.as_str()]).collect();
    let desc: Vec<_> = b
        .boons
        .iter()
        .map(|id| {
            format!(
                "{}  ·  {}",
                god(id).unwrap_or("Goal"),
                goal_slot(id).unwrap_or("Support")
            )
        })
        .collect();
    let goals: Vec<_> = ids.iter().zip(&desc).map(|(id, s)| Goal(s, id)).collect();
    let hammers: Vec<_> = b.hammers.iter().map(String::as_str).collect();
    f(&Plan {
        name: &b.name,
        play: "Your path, in priority order. Mark each boon as you find it.",
        goals: &goals,
        hammers: if hammers.is_empty() {
            plan.hammers
        } else {
            &hammers
        },
        duo: None,
        ..*plan
    })
}
impl Build {
    pub fn index(&self) -> Option<usize> {
        PLANS.iter().position(|p| p.aspect == self.aspect)
    }
    pub fn validate(&self) -> Result<()> {
        ensure!(self.index().is_some(), "choose a valid Aspect");
        ensure!(
            !self.name.trim().is_empty()
                && self.name.chars().count() <= 32
                && !self.name.chars().any(char::is_control),
            "use a name of 1–32 characters"
        );
        ensure!(
            (1..=8).contains(&self.boons.len()) && self.hammers.len() <= 2,
            "choose 1–8 boons and up to 2 Hammers"
        );
        let mut slots = BTreeSet::new();
        let mut seen = BTreeSet::new();
        for id in self.boons.iter().chain(&self.hammers) {
            ensure!(
                !id.is_empty()
                    && id.len() <= 96
                    && id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
                    && seen.insert(id),
                "invalid or repeated item"
            );
        }
        for id in &self.boons {
            ensure!(
                goal_slot(id).is_none_or(|s| slots.insert(s)),
                "two boons use the same slot"
            );
        }
        Ok(())
    }
    pub fn shift(&mut self, id: &str, by: isize) -> bool {
        for list in [&mut self.boons, &mut self.hammers] {
            if let Some(i) = list.iter().position(|v| v == id) {
                let j = i.saturating_add_signed(by).min(list.len() - 1);
                list.swap(i, j);
                return i != j;
            }
        }
        false
    }
    pub fn replacing(&self, id: &str) -> Option<&str> {
        let slot = goal_slot(id)?;
        self.boons
            .iter()
            .find(|k| k.as_str() != id && goal_slot(k) == Some(slot))
            .map(String::as_str)
    }
    pub fn toggle(&mut self, id: &str, hammer: bool) {
        let list = if hammer {
            &mut self.hammers
        } else {
            &mut self.boons
        };
        if list.iter().any(|k| k == id) {
            list.retain(|k| k != id);
            return;
        }
        if !hammer
            && let Some(slot) = goal_slot(id)
            && let Some(old) = list.iter_mut().find(|k| goal_slot(k) == Some(slot))
        {
            *old = id.into();
            return;
        }
        if list.len() < if hammer { 2 } else { 8 } {
            list.push(id.into());
        }
    }
    pub fn suggest(&self) -> Vec<(String, String)> {
        let Some(i) = self.index() else { return vec![] };
        let p = &PLANS[i];
        let mut candidates = Vec::new();
        let mut seen = BTreeSet::new();
        for (plan, priority) in PLANS.iter().enumerate().map(|(j, q)| {
            (
                q,
                if i == j {
                    100
                } else if p.weapon == q.weapon {
                    32
                } else {
                    0
                },
            )
        }) {
            let hits = plan
                .goals
                .iter()
                .filter(|g| self.boons.iter().any(|b| g.1.contains(&b.as_str())))
                .count() as i32;
            if priority == 0 && hits == 0 {
                continue;
            }
            for (rank, g) in plan.goals.iter().enumerate() {
                if self.boons.iter().any(|id| g.1.contains(&id.as_str())) {
                    continue;
                }
                for (alt, &id) in g.1.iter().enumerate() {
                    if god(id).is_none()
                        || goal_slot(id)
                            .is_some_and(|s| self.boons.iter().any(|k| goal_slot(k) == Some(s)))
                    {
                        continue;
                    }
                    let affinity = self.boons.iter().any(|b| god(b) == god(id));
                    candidates.push((
                        priority + hits * 55 + if affinity { 14 } else { 0 }
                            - rank as i32 * 8
                            - alt as i32,
                        id,
                        g.0,
                    ));
                }
            }
        }
        candidates.sort_by_key(|r| std::cmp::Reverse(r.0));
        candidates
            .into_iter()
            .filter(|(_, s, _)| seen.insert(*s))
            .take(3)
            .map(|(_, id, why)| (id.into(), why.into()))
            .collect()
    }
}
fn slug(name: &str) -> String {
    name.to_lowercase()
        .replace(['’', '\''], "")
        .replace('ë', "e")
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}
fn weapon(p: &Plan) -> String {
    slug(plans::weapon(p.weapon)).replace("witchs-", "witch-")
}
fn aspect(p: &Plan) -> String {
    match plans::aspect(p.aspect) {
        "Melinoë" => format!("aspect-of-melinoe-{}", weapon(p)),
        "Morrigan" => "aspect-of-the-morrigan".into(),
        s => format!("aspect-of-{}", slug(s)),
    }
}
pub fn import(raw: &str, base: usize) -> Result<Build> {
    let text = raw.trim();
    ensure!(text.len() < 16384, "input too long");
    let items = options();
    let b: Build = if text.starts_with('{') {
        serde_json::from_str(text)?
    } else {
        let query = text
            .strip_prefix("https://brokenbuilds.gg/hades-ii/tools/boon-synergy-explorer?")
            .context("Paste a BrokenBuilds Boon Synergy Explorer URL or Buddy build JSON")?;
        let arg = |k: &str| {
            query
                .split('&')
                .filter_map(|s| s.split_once('='))
                .find(|p| p.0 == k)
                .map(|p| p.1)
                .filter(|s| !s.is_empty())
        };
        ensure!(arg("hex").is_none(), "Hex imports are not supported");
        let p = if let Some(a) = arg("aspect") {
            PLANS
                .iter()
                .find(|p| aspect(p) == a)
                .context("unknown Aspect")?
        } else {
            &PLANS[base]
        };
        ensure!(
            arg("weapon").is_none_or(|w| weapon(p) == w),
            "weapon and Aspect disagree"
        );
        let mut b = Build {
            name: format!("{} · Imported", plans::aspect(p.aspect)),
            aspect: p.aspect.into(),
            ..Default::default()
        };
        for key in arg("boons")
            .context("link has no boons")?
            .replace("%2C", ",")
            .replace("%2c", ",")
            .split(',')
        {
            let id = items
                .iter()
                .find(|id| {
                    format!(
                        "{}-{}",
                        god(id).unwrap_or_default().to_lowercase(),
                        slug(&label(id))
                    ) == key
                })
                .with_context(|| format!("Unsupported boon: {key}"))?;
            b.boons.push(id.clone());
        }
        b
    };
    b.validate()?;
    ensure!(
        b.boons.iter().all(|id| items.contains(id)),
        "unknown boon for this installation"
    );
    let allowed = hammers(&PLANS[b.index().unwrap()]);
    ensure!(
        b.hammers.iter().all(|id| allowed.contains(id)),
        "unknown Hammer for this weapon"
    );
    Ok(b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        advisor::{Decision, Kind},
        model::Offer,
    };
    const LINK: &str = "https://brokenbuilds.gg/hades-ii/tools/boon-synergy-explorer?weapon=witch-staff&aspect=aspect-of-momus&boons=zeus-heaven-strike%2Capollo-lucid-gain";
    #[test]
    fn links_and_conflicts() {
        let mut b = import(LINK, 2).unwrap();
        assert_eq!(b.index(), Some(0));
        assert_eq!(b.boons, ["ZeusWeaponBoon", "ApolloManaBoon"]);
        b.toggle("AresWeaponBoon", false);
        assert_eq!(b.boons[0], "AresWeaponBoon");
        assert!(import(&LINK.replace("apollo-lucid-gain", "other"), 0).is_err());
        assert!(import(&LINK.replace("witch-staff", "black-coat"), 0).is_err());
        assert!(import(&LINK.replace("apollo-lucid-gain", "apollo-nova-strike"), 0).is_err());
    }
    #[test]
    fn own_path_and_advice() -> Result<()> {
        let b = import(LINK, 1)?;
        let book = Book {
            builds: vec![b],
            active: Some(0),
        };
        let dir = tempfile::tempdir()?;
        let file = dir.path().join("builds.json");
        book.write(&file)?;
        let saved = Book::read(&file)?;
        assert_eq!(saved.selected(), book.selected());
        let d = Decision {
            kind: Kind::Door,
            options: vec![Offer::new("ApolloUpgrade"), Offer::new("ZeusUpgrade")],
            ..Default::default()
        };
        let result = run(&PLANS[0], saved.selected(), |p| d.rank_for(p))?.unwrap();
        assert_eq!(result.index, 1);
        Ok(())
    }
    #[test]
    fn changing_priority_changes_advice_and_preserves_equipment() -> Result<()> {
        let mut b = import(LINK, 0)?;
        let d = Decision {
            options: b.boons.iter().map(|id| Offer::new(id)).collect(),
            ..Default::default()
        };
        let advise = |b: &Build| {
            run(&PLANS[0], Some(b), |p| d.rank_for(p))
                .unwrap()
                .unwrap()
                .index
        };
        assert_eq!(advise(&b), 0);
        assert!(b.shift("ApolloManaBoon", -1));
        assert_eq!(advise(&b), 1);
        assert!(!b.shift("ApolloManaBoon", -1));
        assert_eq!(b.replacing("HeraWeaponBoon"), Some("ZeusWeaponBoon"));
        b.toggle("HeraWeaponBoon", false);
        assert_eq!(b.boons, ["ApolloManaBoon", "HeraWeaponBoon"]);
        b.hammers = PLANS[0]
            .hammers
            .iter()
            .take(2)
            .map(|s| s.to_string())
            .collect();
        let hammer = b.hammers[0].clone();
        assert!(b.shift(&hammer, 1));
        assert_eq!(b.hammers[1], hammer);
        b.validate()
    }
    #[test]
    fn suggestions_fill_unused_slots() {
        for p in PLANS {
            let b = Build {
                aspect: p.aspect.into(),
                boons: vec!["ZeusWeaponBoon".into()],
                ..Default::default()
            };
            let next = b.suggest();
            assert_eq!(next.len(), 3);
            assert!(next.iter().all(|(id, _)| goal_slot(id) != Some("Weapon")));
        }
    }
}
