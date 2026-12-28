use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Offer {
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub details: std::collections::BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bonus_permille: Option<u16>,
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
    pub fn metric(&self, key: &str) -> Option<u32> {
        self.details.get(key)?.parse().ok()
    }
    pub fn valid_details(&self) -> bool {
        self.details.len() <= 24
            && self.details.iter().all(|(k, v)| {
                [k, v].into_iter().all(|s| {
                    !s.is_empty()
                        && s.len() <= 96
                        && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                })
            })
    }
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub combat: Option<crate::combat::Combat>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live: Option<crate::live::State>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub room_id: String,
    pub number: u32,
    pub revision: u32,
    pub weapon: String,
    pub aspect: String,
    pub route: String,
    pub seconds: Option<u32>,
    pub fear: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub health: Option<[u32; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defiance: Option<[u32; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spent_here: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spent_total: Option<u32>,
    pub depth: Option<u32>,
    pub outcome: String,
    pub traits: Vec<String>,
    pub screens: Vec<Screen>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reward: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_pool: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exits: Vec<String>,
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
fn reward_name(kind: Option<&str>, loot: &Value) -> Option<String> {
    match kind {
        Some("MetaCardPointsCommonDrop") => Some("Ashes".into()),
        Some("MetaCurrencyDrop" | "MetaCurrencyBigDrop") => Some("Bones".into()),
        Some("GiftDrop") => Some("Nectar".into()),
        Some("MaxHealthDrop") => Some("Centaur Heart".into()),
        Some("MaxManaDrop") => Some("Soul Tonic".into()),
        Some("WeaponUpgrade") => Some("Daedalus Hammer".into()),
        Some("StackUpgrade") => Some("Pom of Power".into()),
        Some("RoomMoneyDrop") => Some("Gold Crowns".into()),
        Some("Boon") => loot
            .as_str()
            .and_then(|k| k.strip_suffix("Upgrade"))
            .filter(|g| crate::icons::GODS.contains(g))
            .map(str::to_owned),
        _ => None,
    }
}

fn night(number: u32, r: &Value) -> Night {
    let hero = &r["Hero"];
    // A nonempty TraitCache can still omit the equipped Aspect and new boons.
    let mut traits: Vec<String> = rows(&hero["Traits"])
        .iter()
        .filter_map(|(_, v)| {
            v["Name"]
                .as_str()
                .filter(|s| !s.is_empty())
                .map(String::from)
        })
        .collect();
    if traits.is_empty() {
        traits.extend(
            r["TraitCache"]
                .as_object()
                .into_iter()
                .flatten()
                .filter(|(_, v)| v.as_f64().is_some_and(|x| x > 0.) || v.as_bool() == Some(true))
                .map(|(k, _)| k.clone()),
        );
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
                    details: Default::default(),
                    bonus_permille: None,
                    id: text(&o["Name"]),
                    rarity: text(&o["Rarity"]),
                    replaces: o["TraitToReplace"].as_str().map(String::from),
                    chosen: flag(&o["Chosen"]),
                    blocked: false,
                })
                .collect(),
        })
        .collect();
    let room = &r["CurrentRoom"];
    let unlocked = flag(&room["ExitsUnlocked"]) == Some(true);
    let reward = if unlocked {
        None
    } else {
        reward_name(room["ChosenRewardType"].as_str(), &room["ForceLootName"])
    };
    let mut exits = Vec::new();
    if unlocked {
        for (id, offer) in rows(&room["OfferedRewards"]) {
            let key = id.to_string();
            let Some(dest) = room["ExitDoorRooms"][&key].as_str() else {
                continue;
            };
            if !room["UnavailableDoors"][&key].is_null() {
                continue;
            }
            let kind = offer["Type"].as_str();
            let label = if kind == Some("TrialUpgrade") && dest.starts_with("Chaos_") {
                Some("Chaos Gate".to_string())
            } else {
                reward_name(kind, &offer["ForceLootName"])
            };
            if let Some(name) = label
                && exits.len() < 4
            {
                exits.push(name);
            }
        }
    }
    let next_pool = match (unlocked, r["NextRewardStoreName"].as_str()) {
        (true, Some("MetaProgress")) => Some("Meta progress".into()),
        (true, Some("RunProgress")) => Some("Run progress".into()),
        _ => None,
    };
    let health = num(&hero["Health"])
        .zip(num(&hero["MaxHealth"]))
        .filter(|&(_, max)| max > 0)
        .map(|(hp, max)| [hp, max]);
    let defiance = hero["LastStands"]
        .as_object()
        .zip(num(&hero["MaxLastStands"]))
        .map(|(t, max)| [t.len() as u32, max]);
    let spent_here = room["LastStandsUsed"].as_object().and_then(|t| {
        t.values()
            .try_fold(0_u32, |sum, v| sum.checked_add(num(v)?))
    });
    Night {
        live: None,
        combat: crate::combat::Combat::checkpoint(r),
        room_id: text(&room["Name"]),
        health,
        defiance,
        spent_here,
        spent_total: num(&hero["LastStandsUsed"]),
        reward,
        next_pool,
        exits,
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
                if h.combat.is_none() {
                    h.combat.clone_from(&n.combat);
                }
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
    fn equipped_traits_override_partial_cache_and_doors_stay_unknown() {
        let mut r = json!({"TraitCache":{"CritFamiliar":1,"ZeusSpecialBoon":1},
           "Hero":{"Traits":{"1":{"Name":"TorchDetonateAspect"},"6":{"Name":"HephaestusSpecialBoon"}}},
           "CurrentRoom":{"ChosenRewardType":"Boon","ForceLootName":"HephaestusUpgrade"},
           "NextRewardStoreName":"MetaProgress"});
        let start = night(1, &r);
        assert_eq!(start.aspect, "TorchDetonateAspect");
        assert_eq!(
            start.traits,
            ["HephaestusSpecialBoon", "TorchDetonateAspect"]
        );
        assert_eq!(start.reward.as_deref(), Some("Hephaestus"));
        assert!(start.next_pool.is_none());
        r["CurrentRoom"]["ExitsUnlocked"] = json!(true);
        let end = night(1, &r);
        assert!(end.reward.is_none());
        assert_eq!(end.next_pool.as_deref(), Some("Meta progress"));
        assert!(end.screens.is_empty());
        r["CurrentRoom"] = json!({"ChosenRewardType":"MetaCardPointsCommonDrop"});
        assert_eq!(night(1, &r).reward.as_deref(), Some("Ashes"));
        assert_eq!(
            night(1, &json!({"TraitCache":{"DaggerHomingThrowAspect":1}})).aspect,
            "DaggerHomingThrowAspect"
        );
    }
    #[test]
    fn recorded_exits_require_matching_destination_and_reward() {
        let mut r = json!({"CurrentRoom":{"ExitsUnlocked":true,"ExitDoorRooms":{"11":"Chaos_01","8":"F_Combat","7":"F_Combat"},"OfferedRewards":{"11":{"Type":"TrialUpgrade"},"10":{"Type":"WeaponUpgrade"},"8":{"Type":"RoomMoneyDrop"},"7":{"Type":"Boon"}},"UnavailableDoors":{"8":true}}});
        assert_eq!(night(1, &r).exits, ["Chaos Gate"]);
        r["CurrentRoom"]["ExitsUnlocked"] = json!(false);
        assert!(night(1, &r).exits.is_empty());
    }
    #[test]
    fn defiance_counts_preserve_missing_and_restored_lives() {
        let before = night(1, &json!({}));
        assert_eq!(
            (before.health, before.defiance, before.spent_here),
            (None, None, None)
        );
        let n = night(
            1,
            &json!({"Hero":{"Health":18,"MaxHealth":85,"LastStands":{"3":{}},"MaxLastStands":3,"LastStandsUsed":4},
            "CurrentRoom":{"LastStandsUsed":{"First":1,"Second":1}}}),
        );
        assert_eq!(n.health, Some([18, 85]));
        assert_eq!(n.defiance, Some([1, 3]));
        assert_eq!(n.spent_here, Some(2));
        assert_eq!(n.spent_total, Some(4));
        let n = night(1, &json!({"Hero":{"LastStands":{},"MaxLastStands":3}}));
        assert_eq!(n.defiance, Some([0, 3]));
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
