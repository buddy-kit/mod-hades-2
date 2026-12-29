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

fn evaluate_combat(
    kind: Kind,
    held: &[&str],
    opts: &[&str],
    combat: &crate::combat::Combat,
) -> crate::live::Prompt {
    let mut p = crate::live::Prompt {
        decision: decision("moros", kind, held, opts),
        ..Default::default()
    };
    p.evaluate(None, None, Some(combat), None);
    p
}

#[test]
fn moros_blows_and_detonations_do_not_double_count() {
    let combat=crate::combat::Combat::parse("c2,ProjectileTorchGhost/3000/ProjectileTorchGhostLarge/2000/ProjectileTorchGhostExplosion/3000/ProjectileTorchOrbitEx/2000,,,WeaponTorch/150,0,100,100,0").unwrap();
    let mut p = evaluate_combat(
        Kind::Hammer,
        &[],
        &["TorchMoveSpeedTrait", "TorchSpecialImpactTrait"],
        &combat,
    );
    p.decision.options[0].bonus_permille = Some(300);
    p.evaluate(None, None, Some(&combat), None);
    assert_eq!(p.estimates, ["~+15.0% before stacking", "30% Moros blasts"]);
    assert_eq!(p.best.as_ref().unwrap().index, 1);
    let bytes = serde_json::to_vec(&p).unwrap();
    let replay: crate::live::Prompt = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(replay, p);
}

#[test]
fn armor_and_lives_change_the_defensive_pick() {
    let mut c = crate::combat::Combat::parse(
        "c2,ProjectileTorchGhost/5000/ProjectileTorchGhostExplosion/5000,,,,280,140,80,0",
    )
    .unwrap();
    let mut p = evaluate_combat(
        Kind::Boon,
        &[],
        &["ApolloWeaponBoon", "ManaToHealthBoon"],
        &c,
    );
    p.decision.health = Some([20, 100]);
    p.decision.options[0].bonus_permille = Some(400);
    p.evaluate(None, Some([0, 3]), Some(&c), None);
    assert_eq!(p.best.as_ref().unwrap().index, 1);
    assert_eq!(p.estimates[1], "~+28 max HP");
    c.armor = Some(80);
    p.evaluate(None, Some([3, 3]), Some(&c), None);
    assert_eq!(p.best.as_ref().unwrap().index, 0);
    p.decision.options[0].blocked = true;
    p.decision.options[1].replaces = Some("HeraSpecialBoon".into());
    p.evaluate(None, None, Some(&c), None);
    assert!(p.best.is_none());
    assert!(p.estimates.iter().all(String::is_empty));
}

#[test]
fn recent_damage_can_switch_pom_without_using_later_picks() {
    let c =
        crate::combat::Combat::parse("c2,MassiveSlamBlast/6500/ZeusEchoStrike/3500,,,,0,80,40,0")
            .unwrap();
    let ids = ["HephaestusSpecialBoon", "ZeusWeaponBoon"];
    let mut p = evaluate_combat(Kind::Pom, &ids, &ids, &c);
    assert_eq!(p.best.as_ref().unwrap().index, 0);
    let recent = crate::combat::Counts::from([("ZeusEchoStrike".into(), 700.)]);
    p.evaluate(None, None, Some(&c), Some(&recent));
    assert_eq!(p.best.as_ref().unwrap().index, 1);
    p.evaluate(None, None, None, None);
    assert!(p.estimates.is_empty() && p.best.is_none());
}

#[test]
fn measured_shave_and_proc_opportunities() {
    let c = crate::combat::Combat::parse(
        "c2,MassiveSlamBlast/9000,,,,120,80,40,0,Shave2/40/BlastHits/30",
    )
    .unwrap();
    let mut p = evaluate_combat(
        Kind::Boon,
        &[],
        &["MassiveDamageBoon", "HephaestusManaBoon"],
        &c,
    );
    p.decision.options[1].rarity = "Rare".into();
    p.evaluate(None, None, Some(&c), None);
    assert!(p.estimates[1].contains("4 HP"));
    assert!(p.best.unwrap().reason.contains("225 extra base"));
}

#[test]
fn additive_stacks_and_proximity_use_matching_hit_samples() {
    let c=crate::combat::Combat::parse("c2,WeaponDagger/20000,,,,20,80,40,0,Attack/20000/AttackBase/10000/AttackSamples/100/AttackRanged/20000/AttackClose/5000").unwrap();
    let mut p = evaluate_combat(
        Kind::Boon,
        &[],
        &["ApolloWeaponBoon", "AphroditeWeaponBoon"],
        &c,
    );
    p.decision.options[0].bonus_permille = Some(400);
    p.decision.options[1].bonus_permille = Some(800);
    p.evaluate(None, None, Some(&c), None);
    assert_eq!(
        p.estimates,
        ["~+20.0% estimated total", "~+20.0% estimated total"]
    );
    p.decision.held.push("AllCloseBoon".into());
    p.evaluate(None, None, Some(&c), None);
    assert_eq!(p.estimates[1], "~+40.0% estimated total");
}

#[test]
fn baskets_balance_budget_duplicates_and_emergency() {
    let mut d = decision(
        "storm",
        Kind::Shop,
        &["ApolloExCastBoon", "ManaToHealthBoon"],
        &[
            "ZeusUpgrade",
            "ZeusUpgrade",
            "StackUpgrade",
            "MaxManaDrop",
            "MaxHealthDrop",
        ],
    );
    d.prices = vec![175, 150, 60, 55, 35];
    d.gold = Some(150);
    let list = d.rank().unwrap().unwrap();
    assert_eq!(list.index, 2);
    assert!(list.reason.contains("Soul Tonic") && list.reason.contains("0 gold left"));
    d.health = Some([20, 90]);
    assert_eq!(pick(&d), Some(4));
    d.health = None;
    d.options[3].blocked = true;
    let single = d.rank().unwrap().unwrap();
    assert_eq!(single.index, 1);
    assert!(single.title.contains("150g"));
}

#[test]
fn recorded_opportunities_and_inactive_infusion() {
    let c=crate::combat::Combat::parse("c2,ProjectileTorchGhost/6000,,,,0,150,95,0,AttackSamples/500/Spent/3000/Gained/900/Floor50/3500/Below50/150,110").unwrap();
    let mut p = evaluate_combat(
        Kind::Boon,
        &[],
        &[
            "ElementalDamageFloorBoon",
            "FocusLightningBoon",
            "HadesManaUrnBoon",
        ],
        &c,
    );
    let req = &mut p.decision.options[0].details;
    req.insert("Requires".into(), "5".into());
    req.insert("Have".into(), "3".into());
    p.evaluate(None, None, Some(&c), None);
    assert_eq!(p.best.as_ref().unwrap().index, 1);
    assert!(p.estimates[1].contains("60 usable"));
    p.decision.options[0]
        .details
        .insert("Have".into(), "5".into());
    p.evaluate(None, None, Some(&c), None);
    assert_eq!(p.best.as_ref().unwrap().index, 0);
    let mut chaos = evaluate_combat(
        Kind::Boon,
        &[],
        &["ChaosWeaponBlessing", "ChaosSpecialBlessing"],
        &c,
    );
    for o in &mut chaos.decision.options {
        o.details.insert("Curse".into(), "ChaosCastCurse".into());
    }
    chaos.evaluate(None, None, Some(&c), None);
    assert_eq!(chaos.best.unwrap().index, 0);
}

#[test]
fn gate_advice_uses_known_health_after_payment_and_never_uses_armor() {
    let mut p = crate::live::Prompt {
        decision: decision("moros", Kind::Door, &[], &["TrialUpgrade", "RoomMoneyDrop"]),
        ..Default::default()
    };
    p.decision.health = Some([80, 100]);
    for (cost, expected) in [(None, 1), (Some(30), 1), (Some(80), 1), (Some(20), 0)] {
        p.health_costs = vec![cost, None];
        p.evaluate(None, Some([2, 3]), None, None);
        assert_eq!(p.best.as_ref().unwrap().index, expected);
    }
    assert!(p.best.as_ref().unwrap().reason.contains("60/100 HP"));
    assert!(p.row_detail(0, false).contains("60 left"));
    p.evaluate(None, Some([0, 3]), None, None);
    assert_eq!(p.best.unwrap().index, 1);
}

#[test]
fn large_shop_takes_one_revive_and_one_heal_without_overflow() {
    let mut ids = vec![
        "LastStandDrop",
        "LastStandShopItem",
        "RoomRewardHealDrop",
        "HealBigDrop",
    ];
    ids.resize(32, "MaxManaDrop");
    let mut d = decision("moros", Kind::Shop, &[], &ids);
    d.health = Some([15, 80]);
    d.gold = Some(100);
    d.prices = vec![60, 50, 45, 40];
    d.prices.resize(32, 10);
    let list = d
        .rank_with_defiance(d.selected().unwrap(), Some([0, 2]))
        .unwrap()
        .unwrap();
    assert_eq!(list.index, 1);
    assert!(
        list.reason.contains("Large heal")
            && list.reason.contains("Soul Tonic")
            && list.reason.contains("0 gold left")
    );
    d.prices.fill(u32::MAX);
    d.gold = Some(u32::MAX);
    let only = d
        .rank_with_defiance(d.selected().unwrap(), Some([0, 2]))
        .unwrap()
        .unwrap();
    assert!(!only.reason.contains(" + "));
}

#[test]
fn prime_cost_respects_usable_capacity_instead_of_current_magick() {
    let mut c = crate::combat::Combat {
        mana: Some(0),
        max_mana: Some(100),
        available_mana: Some(20),
        ..Default::default()
    };
    let mut p = evaluate_combat(
        Kind::Boon,
        &[],
        &["ArmorBoon", "ReserveManaHitShieldBoon"],
        &c,
    );
    p.decision.health = Some([15, 80]);
    p.decision.options[1]
        .details
        .insert("TooltipManaReservation".into(), "25000".into());
    p.evaluate(None, Some([0, 2]), Some(&c), None);
    assert!(p.best.is_none());
    assert!(p.estimates.iter().all(|e| e.contains("only 20 available")));
    c.available_mana = Some(25);
    p.evaluate(None, Some([0, 2]), Some(&c), None);
    assert_eq!(p.best.unwrap().index, 1);
    assert!(p.estimates[1].contains("0 usable"));
}
