use crate::{
    advisor::{Advice, Decision, Kind},
    builds,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct State {
    pub room: String,
    pub gold: Option<u32>,
    pub rolls: Option<u32>,
    pub picks: u32,
    pub last_pick: String,
    pub prompt: Option<Prompt>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Prompt {
    pub decision: Decision,
    pub reroll: Option<(u32, u32)>,
    pub health_costs: Vec<Option<u32>>,
    #[serde(skip)]
    pub lives: Option<[u32; 2]>,
    pub build: String,
    pub best: Option<Advice>,
    pub hint: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub estimates: Vec<String>,
}
impl Prompt {
    pub fn evaluate(
        &mut self,
        custom: Option<&builds::Build>,
        defiance: Option<[u32; 2]>,
        combat: Option<&crate::combat::Combat>,
        recent: Option<&crate::combat::Counts>,
    ) {
        let d = &self.decision;
        let Ok(plan) = d.selected() else { return };
        builds::run(plan, custom, |p| {
            self.build = p.name.into();
            let impacts = crate::advisor::impact::assess(d, combat, recent, defiance);
            self.best = d
                .rank_with_impact(p, defiance, &impacts, &self.health_costs)
                .ok()
                .flatten();
            self.estimates = impacts.iter().map(|v| v.detail.clone()).collect();
            if self.estimates.iter().all(String::is_empty) {
                self.estimates.clear();
            }
            self.hint = if self.best.is_none() && impacts.iter().all(|v| v.points == 0) {
                self.reroll
                    .and_then(|(rolls, cost)| d.reroll(p, rolls, cost))
            } else {
                None
            };
        });
    }
    pub fn message(&self) -> String {
        if let Some(a) = &self.best {
            let mut message = format!("{}   /   {}\n{}", self.build, a.title, a.reason);
            if matches!(self.decision.kind, Kind::Shop | Kind::Door) {
                let info = self.row_detail(a.index, false);
                if !info.is_empty() {
                    message.push_str(&format!("\n{info}"));
                }
            }
            for (row, value) in self.decision.options.iter().zip(&self.estimates).take(4) {
                if !value.is_empty() {
                    let line = format!("\n{} · {value}", crate::plans::label(&row.id));
                    if message.len() + line.len() <= 500 {
                        message.push_str(&line)
                    }
                }
            }
            message
        } else if let Some(s) = &self.hint {
            format!("{}   /   Reroll\n{s}", self.build)
        } else {
            String::new()
        }
    }
    pub fn title(&self) -> &'static str {
        match self.decision.kind {
            Kind::Boon => "Boon choices",
            Kind::Hammer => "Daedalus Hammer",
            Kind::Pom => "Pom of Power",
            Kind::Door => "Exits",
            Kind::Shop
                if self
                    .decision
                    .options
                    .first()
                    .is_some_and(|o| o.metric("Well") == Some(1)) =>
            {
                "Well of Charon"
            }
            Kind::Shop => "Charon’s shop",
        }
    }
    #[cfg(any(target_os = "macos", test))]
    pub fn detail(&self, i: usize) -> String {
        self.row_detail(i, true)
    }
    fn direction(&self, index: usize) -> Option<String> {
        let options = &self.decision.options;
        let mut words = vec![];
        for (axis, lo, hi) in [("Y", "Upper", "Lower"), ("X", "Left", "Right")] {
            let coords: Vec<_> = options.iter().filter_map(|o| o.metric(axis)).collect();
            let min = *coords.iter().min()?;
            let max = *coords.iter().max()?;
            if max - min < 80 {
                continue;
            }
            let here = options.get(index)?.metric(axis)?;
            let pos = u64::from(here - min) * 3;
            let span = u64::from(max - min);
            if pos < span {
                words.push(lo)
            } else if pos > span * 2 {
                words.push(hi)
            }
        }
        (!words.is_empty()).then(|| words.join(" "))
    }
    pub fn row_detail(&self, i: usize, show_pick: bool) -> String {
        let d = &self.decision;
        let o = &d.options[i];
        let mut tags = vec![];
        if let Some(dir) = self.direction(i) {
            tags.push(dir)
        }
        if o.metric("Revealed") == Some(1) {
            tags.push("Chaos reveal".into());
        }
        for key in ["Extra2", "Extra3", "Extra4"] {
            if let Some(extra) = o.details.get(key) {
                tags.push(format!("+ {}", crate::plans::label(extra)))
            }
        }
        if !o.rarity.is_empty() {
            tags.push(o.rarity.clone());
        }
        if let Some(curse) = o.details.get("Curse") {
            tags.push(crate::plans::label(curse));
        }
        if let Some(level) = o.metric("Level") {
            tags.push(o.metric("Previous").map_or_else(
                || format!("Lv.{level}"),
                |prev| format!("Lv.{prev} → {level}"),
            ));
        }
        if let Some(n) = o.metric("Turns") {
            tags.push(format!("{n} remaining"));
        }
        if let Some(n) = o.metric("Rarify") {
            tags.push(format!("{n} rarity uses"));
        }
        if let Some(n) = o.metric("Requires")
            && let Some(element) = o.details.get("Element")
        {
            let have = o
                .metric("Have")
                .map(|v| format!("{v}/"))
                .unwrap_or_default();
            tags.push(format!(
                "{have}{n} {} required",
                crate::plans::label(element)
            ));
        }
        for k in [
            "Damage",
            "TooltipDamage",
            "DamageBonus",
            "TooltipDamageBonus",
            "Amount",
            "HealAmount",
            "Interval",
            "Cooldown",
            "Fuse",
            "ManaCost",
            "TooltipCost",
            "TooltipManaReservation",
            "Duration",
            "StrikeChance",
            "MaxStrikes",
            "EchoThreshold",
            "Health",
            "Multiplier",
            "Mana",
            "ManaCostAddition",
            "Bounces",
            "TooltipFloor",
        ] {
            if let Some(v) = o.metric(k) {
                tags.push(format!(
                    "{} {}",
                    k.trim_start_matches("Tooltip"),
                    v as f64 / 1000.
                ));
            }
        }
        if let Some(cost) = self.health_costs.get(i).copied().flatten() {
            tags.push(match d.health {
                Some([hp, _]) if cost > 0 && !o.blocked => {
                    format!("{cost} HP · {} left", hp.saturating_sub(cost))
                }
                _ => format!("{cost} HP"),
            });
        }
        if let Some(price) = d.prices.get(i) {
            tags.push(format!("{price} gold"));
        }
        if let Some(old) = &o.replaces {
            tags.push(format!("Swap {}", crate::plans::label(old)));
        }
        if o.blocked {
            tags.push("Locked".into());
        } else if d
            .prices
            .get(i)
            .zip(d.gold)
            .is_some_and(|(cost, g)| *cost > g)
        {
            tags.push("Too costly".into());
        } else if show_pick && self.best.as_ref().is_some_and(|a| a.index == i) {
            tags.push("Pick".into());
        }
        if let Some(value) = self.estimates.get(i).filter(|v| !v.is_empty()) {
            tags.push(value.clone());
        }
        tags.join("  ·  ")
    }
}
mod stream;
pub use stream::*;
