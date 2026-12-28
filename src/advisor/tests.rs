use super::*;
fn decision(plan: &str, kind: Kind, held: &[&str], options: &[&str]) -> Decision {
    Decision {
        plan: plan.into(),
        kind,
        held: held.iter().map(|k| k.to_string()).collect(),
        options: options.iter().map(|id| Offer::new(id)).collect(),
        ..Default::default()
    }
}
fn pick(d: &Decision) -> Option<usize> {
    d.rank().unwrap().map(|v| v.index)
}
#[test]
fn all_plans() {
    for p in PLANS {
        let mut d = decision(p.key, Kind::Boon, &[], &["Unknown", p.goals[0].1[0]]);
        assert_eq!(pick(&d), Some(1), "{}", p.key);
        d.options[1].blocked = true;
        assert_eq!(pick(&d), None);
        d.kind = Kind::Hammer;
        d.options = vec![Offer::new(p.hammers[1]), Offer::new(p.hammers[0])];
        assert_eq!(pick(&d), Some(1));
        d.aspect = Some("mod".into());
        assert_eq!(pick(&d), None);
    }
}
#[test]
fn doors() {
    let mut d: Decision = serde_json::from_str(include_str!("../../tests/door.json")).unwrap();
    assert_eq!(pick(&d), Some(1));
    d.options[1].id = "MaxHealthDrop".into();
    d.health = Some([20, 100]);
    assert_eq!(pick(&d), Some(1));
    d.health = Some([100, 100]);
    assert_eq!(pick(&d), Some(0));
    d.options[1].blocked = true;
    assert_eq!(pick(&d), None);
    d.options[1] = Offer::new("Hidden");
    assert_eq!(pick(&d), None);
    d.options[1] = Offer::new("StackUpgrade");
    assert_eq!(pick(&d), None);
}
#[test]
fn future_duo() {
    let d = decision(
        "storm",
        Kind::Boon,
        &["ApolloExCastBoon"],
        &["ZeusManaBoon", "ZeusWeaponBoon"],
    );
    assert_eq!(pick(&d), Some(1));
    assert!(d.rank().unwrap().unwrap().reason.contains("both"));
}
#[test]
fn swaps() {
    let mut d = decision(
        "steam",
        Kind::Boon,
        &["PoseidonCastBoon"],
        &["HestiaCastBoon", "HestiaSprintBoon"],
    );
    d.options[0].replaces = Some("PoseidonCastBoon".into());
    assert_eq!(pick(&d), Some(1));
    d.options.pop();
    assert_eq!(pick(&d), None);
}
#[test]
fn origination() {
    let mut d = decision(
        "pan",
        Kind::Boon,
        &["HestiaSpecialBoon"],
        &["HestiaWeaponBoon", "ZeusWeaponBoon"],
    );
    d.origination = true;
    assert_eq!(pick(&d), Some(1));
    d.options[1].replaces = Some("HestiaSpecialBoon".into());
    assert_eq!(pick(&d), None);
}
#[test]
fn budget_and_levels() {
    let mut d = decision(
        "pan",
        Kind::Shop,
        &[],
        &["HestiaSpecialBoon", "HeraManaBoon"],
    );
    assert!(d.rank().is_err());
    d.prices = vec![150, 90];
    d.gold = Some(100);
    assert_eq!(pick(&d), Some(1));
    d.kind = Kind::Pom;
    assert_eq!(pick(&d), None);
    d.held.push("HeraManaBoon".into());
    assert_eq!(pick(&d), Some(1));
}
#[test]
fn every_aspect_has_a_distinct_plan_and_two_hammers() {
    use crate::plans::{aspect, weapon};
    let mut keys = BTreeSet::new();
    let mut aspects = BTreeSet::new();
    let mut weapons = std::collections::BTreeMap::new();
    for p in PLANS {
        assert!(keys.insert(p.key));
        assert!(aspects.insert(p.aspect));
        *weapons.entry(p.weapon).or_insert(0) += 1;
        assert!(
            !aspect(p.aspect).starts_with("Unknown") && !weapon(p.weapon).starts_with("Unknown")
        );
        assert!(p.hammers.len() >= 2);
        for g in p.goals {
            assert!(!g.1.is_empty());
            for id in g.1 {
                assert!(god(id).is_some(), "{id}");
            }
        }
    }
    assert_eq!(weapons.len(), 6);
    assert!(weapons.values().all(|n| *n == 4));
}
#[test]
fn shop_only_ranks_affordable_visible_rewards() {
    let mut d = decision(
        "storm",
        Kind::Shop,
        &["ApolloExCastBoon"],
        &["ZeusUpgrade", "StackUpgrade"],
    );
    d.prices = vec![150, 100];
    d.gold = Some(120);
    assert_eq!(pick(&d), Some(1));
    d.gold = Some(170);
    assert_eq!(pick(&d), Some(0));
    d.gold = Some(25);
    assert_eq!(pick(&d), None);
}

#[test]
fn targets_respect_equipped_slots_and_room_god() {
    let p = crate::plans::PLANS
        .iter()
        .find(|p| p.key == "moros")
        .unwrap();
    let mut n = crate::model::Night {
        traits: vec!["HephaestusSpecialBoon".into()],
        ..Default::default()
    };
    assert_eq!(super::targets(&n, p), ["ApolloWeaponBoon", "HeraManaBoon"]);
    n.reward = Some("Daedalus Hammer".into());
    assert_eq!(super::targets(&n, p), p.hammers);
    n.traits.push(p.hammers[0].into());
    assert_eq!(super::targets(&n, p), p.hammers[1..]);
    n.reward = Some("Demeter".into());
    assert_eq!(
        super::targets(&n, p),
        ["DemeterManaBoon", "DemeterCastBoon"]
    );
}

#[test]
fn moros_values_a_hammer_over_gold() {
    let d = decision(
        "moros",
        Kind::Door,
        &["HephaestusSpecialBoon"],
        &["RoomMoneyDrop", "WeaponUpgrade"],
    );
    assert_eq!(pick(&d), Some(1));
}

#[test]
fn moros_gives_the_orbit_more_time() {
    let mut d = decision(
        "moros",
        Kind::Hammer,
        &["HephaestusSpecialBoon"],
        &[
            "TorchSpecialImpactTrait",
            "TorchAttackSpeedTrait",
            "TorchLongevityTrait",
        ],
    );
    assert_eq!(pick(&d), Some(0));
    d.options.swap(0, 2);
    assert_eq!(pick(&d), Some(2));
    d.options[2].blocked = true;
    assert_ne!(pick(&d), Some(2));
}
#[test]
fn moros_second_hammer_and_survival_budget() {
    let mut d = decision(
        "moros",
        Kind::Door,
        &["TorchSpecialImpactTrait"],
        &["RoomMoneyDrop", "TrialUpgrade", "WeaponUpgrade"],
    );
    assert_eq!(pick(&d), Some(2));
    assert!(d.rank().unwrap().unwrap().reason.contains("Hidden Helix"));
    d.options[2].blocked = true;
    assert_eq!(pick(&d), Some(0));
    let mut d = decision(
        "moros",
        Kind::Shop,
        &[],
        &["HeraUpgrade", "LastStandDrop", "RoomRewardHealDrop"],
    );
    let rank = |d: &Decision, left: u32| {
        d.rank_with_defiance(d.selected().unwrap(), Some([left, 3]))
            .unwrap()
            .map(|a| a.index)
    };
    d.health = Some([26, 85]);
    d.prices = vec![150, 200, 50];
    d.gold = Some(240);
    assert_eq!(rank(&d, 0), Some(1));
    assert_eq!(rank(&d, 1), Some(2));
    d.gold = Some(115);
    assert_eq!(rank(&d, 0), Some(2));
    d.health = Some([85, 85]);
    assert_eq!(rank(&d, 3), None);
    d.gold = Some(240);
    assert_eq!(rank(&d, 3), Some(0));
    assert_eq!(pick(&d), Some(0));
}
