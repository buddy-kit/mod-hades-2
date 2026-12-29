pub mod impact;
use crate::{
    model::Offer,
    plans::{PLANS, Plan, goal_slot, god, label},
};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    #[default]
    Boon,
    Door,
    Hammer,
    Pom,
    Shop,
}
#[derive(Clone, Default, Debug, Deserialize, Serialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Decision {
    pub plan: String,
    pub kind: Kind,
    pub held: Vec<String>,
    pub options: Vec<Offer>,
    pub health: Option<[u32; 2]>,
    pub gold: Option<u32>,
    pub prices: Vec<u32>,
    pub origination: bool,
    pub aspect: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Advice {
    pub index: usize,
    pub title: String,
    pub reason: String,
}
pub fn has(held: &[String], id: &str) -> bool {
    held.iter().any(|k| k == id)
}
pub fn satisfied(held: &[String], ids: &[&str]) -> bool {
    ids.iter().any(|k| has(held, k))
}
/// Prefer the checkpoint's god when an unfinished goal has a matching alternative.
pub fn targets<'a>(n: &crate::model::Night, p: &Plan<'a>) -> Vec<&'a str> {
    if n.reward.as_deref() == Some("Daedalus Hammer") {
        return p
            .hammers
            .iter()
            .copied()
            .filter(|id| !has(&n.traits, id))
            .take(3)
            .collect();
    }
    let mut goals = Vec::new();
    for goal in p.goals {
        if satisfied(&n.traits, goal.1) {
            continue;
        }
        let available = || {
            goal.1.iter().copied().filter(|id| {
                goal_slot(id)
                    .is_none_or(|slot| !n.traits.iter().any(|k| goal_slot(k) == Some(slot)))
            })
        };
        let matches = |id: &&str| n.reward.as_deref().is_some_and(|g| god(id) == Some(g));
        if let Some(id) = available().find(matches).or_else(|| available().next()) {
            goals.push(id);
        }
    }
    if let Some(g) = n.reward.as_deref() {
        goals.sort_by_key(|id| god(id) != Some(g));
    }
    goals.truncate(2);
    goals
}

pub fn apply(held: &mut Vec<String>, offer: &Offer) {
    if let Some(old) = &offer.replaces {
        held.retain(|k| k != old)
    }
    if let Some(slot) = goal_slot(&offer.id) {
        held.retain(|k| goal_slot(k) != Some(slot))
    }
    if !has(held, &offer.id) {
        held.push(offer.id.clone())
    }
}
fn curses(held: &[String]) -> usize {
    held.iter()
        .filter_map(|k| {
            let g = god(k)?;
            let slot = goal_slot(k)?;
            matches!(
                (g, slot),
                ("Zeus", "Weapon" | "Special" | "Sprint")
                    | ("Hera", "Weapon" | "Special" | "Sprint")
                    | ("Demeter", "Weapon" | "Special" | "Cast" | "Sprint")
                    | ("Hestia", "Weapon" | "Special" | "Cast")
                    | ("Apollo", "Cast" | "Sprint")
                    | ("Poseidon", "Cast")
                    | ("Aphrodite", "Cast" | "Sprint" | "Mana")
            )
            .then_some(g)
        })
        .collect::<BTreeSet<_>>()
        .len()
}
type Scored = (i32, std::cmp::Reverse<u32>, usize, String);

fn purchase_group(id: &str) -> &str {
    match id {
        "LastStandDrop" | "LastStandShopItem" => "revive",
        "RoomRewardHealDrop" | "HealBigDrop" | "HealDropRange" => "heal",
        _ => id,
    }
}

impl Decision {
    // At most one purchase per effect. Cost is untrusted, so index by bounded score.
    fn basket(&self, scored: &[Scored], budget: u32) -> Option<(u32, Vec<usize>)> {
        use std::collections::BTreeMap;
        let mut groups = BTreeMap::<_, Vec<usize>>::new();
        let mut required = None;
        for (i, (points, _, row, _)) in scored.iter().enumerate().rev() {
            if *points <= 0 {
                continue;
            }
            let id = &self.options[*row].id;
            let group = purchase_group(id);
            if *points >= 145
                && (matches!(group, "heal" | "revive") || id.starts_with("MaxHealthDrop"))
            {
                required.get_or_insert(group);
            }
            groups.entry(group).or_default().push(i);
        }
        let mut choices = BTreeMap::from([(0, (0u32, 0u32))]);
        for (group, rows) in groups {
            let mut next = if required == Some(group) {
                BTreeMap::new()
            } else {
                choices.clone()
            };
            for i in rows {
                let (points, price, _, _) = scored[i];
                for (&value, &(spent, mask)) in &choices {
                    let Some(cost) = spent.checked_add(price.0).filter(|c| *c <= budget) else {
                        continue;
                    };
                    let entry = next
                        .entry(value + points)
                        .or_insert((cost, mask | (1 << i)));
                    if cost < entry.0 {
                        *entry = (cost, mask | (1 << i));
                    }
                }
            }
            choices = next;
        }
        let (_, (cost, mask)) = choices.pop_last()?;
        let mut indices: Vec<_> = (0..scored.len())
            .rev()
            .filter(|i| mask & (1 << i) != 0)
            .collect();
        if let Some(key) = required {
            indices.sort_by_key(|i| purchase_group(&self.options[scored[*i].2].id) != key);
        }
        (!indices.is_empty()).then_some((cost, indices))
    }

    pub fn selected(&self) -> Result<&'static Plan<'static>> {
        PLANS
            .iter()
            .find(|p| p.key == self.plan)
            .context("unknown build")
    }
    pub fn rank(&self) -> Result<Option<Advice>> {
        self.rank_for(self.selected()?)
    }
    pub fn rank_for(&self, p: &Plan) -> Result<Option<Advice>> {
        self.rank_with_defiance(p, None)
    }
    pub fn rank_with_defiance(
        &self,
        p: &Plan,
        defiance: Option<[u32; 2]>,
    ) -> Result<Option<Advice>> {
        self.rank_with_impact(p, defiance, &[], &[])
    }
    pub fn rank_with_impact(
        &self,
        p: &Plan,
        defiance: Option<[u32; 2]>,
        impacts: &[impact::Impact],
        health_costs: &[Option<u32>],
    ) -> Result<Option<Advice>> {
        ensure!(
            self.options.len() <= 32 && self.held.len() <= 512,
            "decision too large"
        );
        if self.aspect.as_deref().is_some_and(|s| s != p.aspect) {
            return Ok(None);
        }
        if self.kind == Kind::Shop {
            ensure!(
                self.prices.len() == self.options.len(),
                "provide a price for every item"
            )
        }
        let available: Vec<_> = self
            .options
            .iter()
            .enumerate()
            .filter(|(i, o)| {
                !o.blocked
                    && impacts.get(*i).is_none_or(|v| !v.unavailable)
                    && !o
                        .metric("Have")
                        .zip(o.metric("Requires"))
                        .is_some_and(|(have, need)| have < need)
                    && !o.id.is_empty()
                    && (self.kind != Kind::Shop || self.gold.is_some_and(|g| self.prices[*i] <= g))
            })
            .collect();
        if available.is_empty()
            || (self.kind == Kind::Door
                && (available.len() < 2
                    || available
                        .iter()
                        .any(|(_, o)| matches!(o.id.as_str(), "Hidden" | "Unknown"))))
        {
            return Ok(None);
        }
        let mut scored: Vec<_> = available
            .iter()
            .filter_map(|&(i, o)| {
                let (points, reason) = if self.kind == Kind::Door
                    || (self.kind == Kind::Shop
                        && (o.id.ends_with("Upgrade")
                            || matches!(
                                o.id.as_str(),
                                "StoreRewardRandomStack" | "LastStandShopItem"
                            )
                            || o.metric("Well") == Some(1)
                            || o.id.contains("Drop")
                            || o.id.starts_with("StackUpgrade")))
                {
                    let mut rewards = std::iter::once(&o.id)
                        .chain(
                            ["Extra2", "Extra3", "Extra4"]
                                .iter()
                                .filter_map(|k| o.details.get(*k)),
                        )
                        .filter_map(|id| {
                            self.door(p, id, defiance, health_costs.get(i).copied().flatten())
                        })
                        .collect::<Vec<_>>();
                    rewards.sort_by_key(|r| r.0);
                    let (score, why) = rewards.pop()?;
                    let cost = health_costs.get(i).copied().flatten();
                    let mut total = score + rewards.iter().map(|r| r.0 / 3).sum::<i32>();
                    let mut reason = why;
                    if let Some(cost) = cost.filter(|c| *c > 0) {
                        let [hp, max] = self.health?;
                        let remaining = hp.checked_sub(cost)?;
                        if max == 0 || remaining <= max / 3 {
                            return None;
                        }
                        total -= ((u64::from(cost) * 40) / u64::from(max)).min(40) as i32;
                        reason.push_str(&format!(" Leaves {remaining}/{max} HP."));
                    }
                    (total, reason)
                } else {
                    let goal = self.boon(p, o);
                    match (goal, impacts.get(i).filter(|v| v.points > 0)) {
                        (Some((base, why)), Some(v)) => (
                            base.max(v.points) + base.min(v.points) / 4,
                            if v.points > base {
                                v.reason.clone()
                            } else {
                                why
                            },
                        ),
                        (Some(goal), None) => goal,
                        (None, Some(v)) => (v.points, v.reason.clone()),
                        (None, None) => return None,
                    }
                };
                let cost = if self.kind == Kind::Shop {
                    self.prices[i]
                } else {
                    0
                };
                Some((points, std::cmp::Reverse(cost), i, reason))
            })
            .collect();
        scored.sort_by_key(|x| (x.0, x.1));
        if self.kind == Kind::Shop && !scored.is_empty() {
            let budget = self.gold.unwrap_or(0);
            let Some((cost, items)) = self.basket(&scored, budget) else {
                return Ok(None);
            };
            let (_, price, index, mut reason) = scored[items[0]].clone();
            for j in items.iter().skip(1) {
                let (_, price, i, _) = scored[*j];
                reason.push_str(&format!(" + {} ({}g)", label(&self.options[i].id), price.0));
            }
            reason.push_str(&format!(" · {} gold left", budget - cost));
            let id = &self.options[index].id;
            let mut title = label(id);
            if self.options.iter().filter(|o| o.id == *id).count() > 1 {
                title.push_str(&format!(" ({}g)", price.0));
            }
            return Ok(Some(Advice {
                index,
                title,
                reason,
            }));
        }
        let Some((score, price, index, reason)) = scored.pop() else {
            return Ok(None);
        };
        if score <= 0 || scored.last().is_some_and(|v| (v.0, v.1) == (score, price)) {
            return Ok(None);
        }
        Ok(Some(Advice {
            index,
            title: label(&self.options[index].id),
            reason,
        }))
    }
    pub fn reroll(&self, p: &Plan, rolls: u32, cost: u32) -> Option<String> {
        if self.kind != Kind::Boon
            || cost == 0
            || cost > rolls
            || !(2..=4).contains(&self.options.len())
            || self
                .options
                .iter()
                .any(|o| o.blocked || o.replaces.is_some() || god(&o.id).is_none())
            || self.options.iter().any(|o| self.boon(p, o).is_some())
        {
            return None;
        }
        let source = god(&self.options.first()?.id)?;
        if self.options.iter().any(|o| god(&o.id) != Some(source)) {
            return None;
        }
        let target = p
            .goals
            .iter()
            .take(2)
            .filter(|g| !satisfied(&self.held, g.1))
            .flat_map(|g| g.1)
            .find(|id| {
                god(id) == Some(source)
                    && goal_slot(id)
                        .is_some_and(|s| !self.held.iter().any(|h| goal_slot(h) == Some(s)))
                    && !self.options.iter().any(|o| o.id == **id)
            })?;
        Some(format!(
            "Consider rerolling for {} · costs {cost} of {rolls}.",
            label(target)
        ))
    }

    fn door(
        &self,
        p: &Plan,
        id: &str,
        defiance: Option<[u32; 2]>,
        cost: Option<u32>,
    ) -> Option<(i32, String)> {
        let held = &self.held;
        if matches!(id, "LastStandDrop" | "LastStandShopItem") {
            let [left, max] = defiance?;
            return (left < max).then(|| {
                (
                    if left == 0 { 155 } else { 86 },
                    format!("Restore a Death Defiance. You have {left} of {max} left."),
                )
            });
        }
        if matches!(id, "RoomRewardHealDrop" | "HealBigDrop" | "HealDropRange") {
            let [hp, max] = self.health?;
            return (hp < max).then(|| {
                (
                    if hp <= max / 3 {
                        150
                    } else if hp <= max / 2 {
                        70
                    } else {
                        15
                    },
                    format!("Recover health before the next fight. You have {hp}/{max} HP."),
                )
            });
        }
        match id {
            "StoreRewardRandomStack" if satisfied(held, p.goals[0].1) => {
                return Some((32, "A random upgrade could improve your core boon.".into()));
            }
            "Shop" if self.gold.is_some_and(|v| v >= 150) => {
                return Some((
                    65,
                    format!("Spend up to {} gold in the next shop.", self.gold?),
                ));
            }
            "RoomMoneyTripleDrop" => {
                return Some((45, "Build a reserve for a costly purchase.".into()));
            }
            "Story" => return Some((43, "Look for help in the character encounter.".into())),
            "SpellDrop" => return Some((29, "Add or improve your Hex.".into())),
            "TrialUpgrade"
                if cost
                    .zip(self.health)
                    .is_some_and(|(cost, [h, m])| m > 0 && h.saturating_sub(cost) > m / 2)
                    && defiance.is_some_and(|[l, _]| l > 0) =>
            {
                return Some((38, "You have reserves to weather a Chaos curse.".into()));
            }
            _ => (),
        }
        if id.starts_with("MaxManaDrop") {
            return Some(if has(held, "ManaToHealthBoon") {
                (48, "More max Magick also feeds Uncanny Fortitude.".into())
            } else {
                (20, "Increase your Magick pool for Ω moves.".into())
            });
        }
        if let Some(n) = id
            .strip_prefix("ClockworkCountdown")
            .and_then(|v| v.parse::<u32>().ok())
        {
            return Some((
                if n <= 1 { 50 } else { 16 },
                format!("Clockwork countdown · {n} remaining."),
            ));
        }
        if matches!(
            id,
            "TemporaryImprovedSecondaryTrait"
                | "TemporaryImprovedWeaponTrait"
                | "TemporaryImprovedCastTrait"
                | "ArmorBoostStore"
                | "TemporaryDoorHealTrait"
        ) {
            return Some((
                if id.contains("Heal") || id.contains("Armor") {
                    35
                } else {
                    24
                },
                "Temporary support for the next encounters.".into(),
            ));
        }
        if matches!(id, "RoomMoneyDrop" | "MoneyDrop") && self.kind == Kind::Door {
            return Some((18, "Save gold for Charon’s next shop.".into()));
        }
        if id.starts_with("MaxHealthDrop") {
            let low = self
                .health
                .is_some_and(|[cur, max]| max > 0 && u64::from(cur) * 3 <= u64::from(max));
            return Some(if low {
                (
                    145,
                    "Health is below a third. Increase your safety margin.".into(),
                )
            } else {
                (22, "Add a health buffer.".into())
            });
        }
        if id == "WeaponUpgrade" {
            let target = p.hammers.iter().find(|h| !has(held, h))?;
            return Some((
                if satisfied(held, p.hammers) { 76 } else { 89 },
                format!("Look for {} or another matching Hammer.", label(target)),
            ));
        }
        if id.starts_with("StackUpgrade") && satisfied(held, p.goals[0].1) {
            return Some((
                57,
                format!(
                    "Try to level {}.",
                    label(p.goals[0].1.iter().find(|id| has(held, id))?)
                ),
            ));
        }
        let g = id.strip_suffix("Upgrade").unwrap_or(id);
        if let Some((duo, a, b)) = p.duo
            && !has(held, duo)
            && (g == a || g == b)
            && p.goals[..2].iter().all(|goal| satisfied(held, goal.1))
        {
            return Some((
                116,
                format!("Both requirements met. {} could appear.", p.name),
            ));
        }
        for (i, goal) in p.goals.iter().enumerate() {
            if !satisfied(held, goal.1)
                && let Some(target) = goal.1.iter().find(|k| {
                    god(k) == Some(g)
                        && !held.iter().any(|h| {
                            goal_slot(k).is_some()
                                && goal_slot(k) == goal_slot(h)
                                && p.goals.iter().any(|goal| goal.1.contains(&h.as_str()))
                        })
                })
            {
                return Some((
                    105 - i as i32 * 11,
                    format!("Look for {}. {}.", label(target), goal.0),
                ));
            }
        }
        None
    }
    fn boon(&self, p: &Plan, o: &Offer) -> Option<(i32, String)> {
        let id = o.id.as_str();
        let held = &self.held;
        let held_goal = p.goals.iter().position(|g| g.1.contains(&id));
        if self.kind == Kind::Pom {
            return (has(held, id)).then_some(held_goal).flatten().map(|i| {
                (
                    90 - i as i32 * 12,
                    format!("Level a core boon. {}.", p.goals[i].0),
                )
            });
        }
        if p.duo.is_some_and(|(duo, _, _)| duo == id) {
            return Some((180, format!("Completes the {} combination.", p.name)));
        }
        if let Some(i) = p.hammers.iter().position(|k| *k == id) {
            return Some((
                120 - i as i32 * 8,
                format!("A preferred Hammer for {}.", p.name),
            ));
        }
        if self.kind == Kind::Hammer {
            return None;
        }
        let mut after = held.clone();
        apply(&mut after, o);
        let lost = p
            .goals
            .iter()
            .any(|g| satisfied(held, g.1) && !satisfied(&after, g.1));
        if lost {
            return None;
        }
        let mut points = 0;
        let mut reasons = vec![];
        if let Some(i) = held_goal
            && !satisfied(held, p.goals[i].1)
        {
            let priority = p.goals[i]
                .1
                .iter()
                .position(|t| *t == id)
                .unwrap_or_default();
            points = 100 - i as i32 * 13 - priority as i32 * 3;
            reasons.push(p.goals[i].0.to_string());
            if p.duo.is_some() && i < 2 && p.goals[..2].iter().all(|g| satisfied(&after, g.1)) {
                points += 23;
                reasons.push(format!("Meets both {} requirements", p.name))
            }
        }
        if self.origination && curses(held) == 1 && curses(&after) >= 2 {
            points += 34;
            reasons.push("Adds a second Olympian curse for Origination".into())
        }
        if points == 0 {
            return None;
        }
        if let Some(old) = &o.replaces {
            points -= 18;
            reasons.push(format!("Replaces {}", label(old)))
        }
        points += match o.rarity.as_str() {
            "Heroic" => 6,
            "Epic" => 4,
            "Rare" => 2,
            _ => 0,
        };
        Some((points, reasons.join(". ") + "."))
    }
}

#[cfg(test)]
mod tests;
