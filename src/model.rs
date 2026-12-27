use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Offer {
    #[serde(alias = "name")]
    pub id: String,
    #[serde(default)]
    pub rarity: String,
    #[serde(default)]
    pub replaces: Option<String>,
    #[serde(default)]
    pub blocked: bool,
    #[serde(default)]
    pub chosen: Option<bool>,
}
impl Offer {
    pub fn new(id: &str) -> Self {
        Self {
            id: id.into(),
            ..Self::default()
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Screen {
    pub room: Option<u32>,
    pub giver: String,
    pub options: Vec<Offer>,
}
impl Screen {
    pub fn pick(&self) -> Option<&Offer> {
        if self.options.iter().any(|o| o.chosen.is_none()) {
            return None;
        }
        let mut picks = self.options.iter().filter(|o| o.chosen == Some(true));
        let o = picks.next()?;
        (picks.next().is_none() && !o.blocked).then_some(o)
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Night {
    pub number: u32,
    pub revision: u32,
    pub weapon: String,
    pub aspect: String,
    pub route: String,
    pub seconds: Option<u32>,
    pub fear: Option<u32>,
    pub depth: Option<u32>,
    pub outcome: String,
    pub traits: Vec<String>,
    pub screens: Vec<Screen>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Profile {
    pub revision: u32,
    pub current: Option<Night>,
    pub history: Vec<Night>,
}

fn text(v: &Value) -> String {
    v.as_str().unwrap_or_default().into()
}
fn num(v: &Value) -> Option<u32> {
    v.as_f64()
        .filter(|n| (0.0..=u32::MAX as f64).contains(n))
        .map(|n| n as u32)
}
fn rows(v: &Value) -> Vec<(u32, &Value)> {
    let mut a: Vec<_> = v
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(k, r)| Some((k.parse().ok()?, r)))
        .collect();
    a.sort_by_key(|x| x.0);
    a
}
fn flag(v: &Value) -> Option<bool> {
    v.as_bool().or_else(|| v.as_str()?.parse().ok())
}
fn night(number: u32, r: &Value) -> Night {
    let hero = &r["Hero"];
    let mut traits: Vec<_> = r["TraitCache"]
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(_, v)| v.as_f64().is_some_and(|x| x > 0.) || v.as_bool() == Some(true))
        .map(|(k, _)| k.clone())
        .collect();
    if traits.is_empty() {
        traits.extend(
            rows(&hero["Traits"])
                .iter()
                .filter_map(|(_, v)| v["Name"].as_str().map(String::from)),
        )
    }
    traits.sort();
    traits.dedup();
    let aspect = traits
        .iter()
        .find(|k| k.ends_with("Aspect"))
        .cloned()
        .unwrap_or_default();
    let weapon = [
        "WeaponStaffSwing",
        "WeaponDagger",
        "WeaponAxe",
        "WeaponLob",
        "WeaponTorch",
        "WeaponSuit",
    ]
    .into_iter()
    .find(|k| {
        [&r["WeaponsCache"], &hero["Weapons"]]
            .iter()
            .any(|v| flag(&v[*k]) == Some(true))
    })
    .unwrap_or_default()
    .into();
    let route = if flag(&r["BiomesReached"]["N"]) == Some(true) {
        "Surface"
    } else if flag(&r["BiomesReached"]["F"]) == Some(true) {
        "Underworld"
    } else {
        "Unknown route"
    };
    let outcome = if flag(&r["Cleared"]) == Some(true) {
        "Cleared"
    } else if r["KilledByName"].as_str().is_some_and(|s| !s.is_empty()) {
        "Defeat"
    } else if r["RunResult"].is_number() {
        "Recorded"
    } else {
        "Checkpoint"
    };
    let screens = rows(&r["LootChoiceHistory"])
        .into_iter()
        .map(|(_, s)| Screen {
            room: num(&s["Depth"]).and_then(|n| n.checked_add(1)),
            giver: text(&s["UpgradeName"]),
            options: rows(&s["UpgradeChoices"])
                .into_iter()
                .map(|(_, o)| Offer {
                    id: text(&o["Name"]),
                    rarity: text(&o["Rarity"]),
                    replaces: o["TraitToReplace"].as_str().map(String::from),
                    chosen: flag(&o["Chosen"]),
                    blocked: false,
                })
                .collect(),
        })
        .collect();
    Night {
        number,
        weapon,
        aspect,
        route: route.into(),
        outcome: outcome.into(),
        revision: num(&r["Revision"]).unwrap_or(0),
        seconds: num(&r["GameplayTime"]),
        fear: num(&r["ShrinePointsCache"]),
        depth: num(&r["RunDepthCache"]),
        traits,
        screens,
    }
}
pub fn profile(root: &Value) -> Profile {
    let mut history: Vec<_> = rows(&root["GameState"]["RunHistory"])
        .into_iter()
        .rev()
        .map(|(i, r)| night(i, r))
        .collect();
    let current = root["CurrentRun"].is_object().then(|| {
        night(
            history.first().map_or(1, |r| r.number.saturating_add(1)),
            &root["CurrentRun"],
        )
    });
    let current = current
        .filter(|n| !n.weapon.is_empty() || !n.screens.is_empty())
        .filter(|n| {
            if let Some(h) = history.first_mut()
                && n.seconds.is_some_and(|t| t > 0)
                && n.seconds == h.seconds
                && n.weapon == h.weapon
                && n.traits == h.traits
                && n.depth == h.depth
                && n.outcome == h.outcome
            {
                if h.screens.is_empty() {
                    h.screens.clone_from(&n.screens)
                }
                return false;
            }
            true
        });
    // CurrentRun can retain the finished night until the next departure.
    let current = current.and_then(|n| {
        if matches!(n.outcome.as_str(), "Defeat" | "Cleared") {
            history.insert(0, n);
            None
        } else {
            Some(n)
        }
    });
    Profile {
        revision: num(&root["Revision"]).unwrap_or(0),
        history,
        current,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn completed_current_is_history() {
        for flag in [json!({"KilledByName":"Enemy"}), json!({"Cleared":true})] {
            let mut run = flag;
            run["WeaponsCache"] = json!({"WeaponTorch":true});
            let p = profile(&json!({"CurrentRun":run}));
            assert!(p.current.is_none());
            assert_eq!(p.history.len(), 1);
        }
    }
    #[test]
    fn no_fabricated_pick() {
        let mut s = Screen {
            room: None,
            giver: "TrialUpgrade".into(),
            options: vec![Offer::new("one"), Offer::new("two")],
        };
        s.options[1].chosen = Some(true);
        assert!(s.pick().is_none());
        s.options[0].chosen = Some(true);
        assert!(s.pick().is_none());
        s.options[0].chosen = Some(false);
        assert_eq!(s.pick().unwrap().id, "two");
    }
    #[test]
    fn numerical_order_and_strings() {
        let p = profile(
            &json!({"CurrentRun":{"LootChoiceHistory":{"1":{"Depth":2,"UpgradeChoices":{"10":{"Chosen":"true","Name":"x"},"2":{"Chosen":"false","Name":"y"}}}}},"GameState":{"RunHistory":{"2":{},"11":{"Cleared":true}}}}),
        );
        assert_eq!(p.history[0].number, 11);
        assert_eq!(p.history[1].outcome, "Checkpoint");
        let n = p.current.unwrap();
        let s = &n.screens[0];
        assert_eq!(s.room, Some(3));
        assert_eq!(s.options[0].id, "y");
        assert_eq!(s.pick().unwrap().id, "x");
    }
}
