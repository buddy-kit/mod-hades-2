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
    pub build: String,
    pub best: Option<Advice>,
    pub hint: Option<String>,
}
impl Prompt {
    pub fn evaluate(&mut self, custom: Option<&builds::Build>, defiance: Option<[u32; 2]>) {
        let d = &self.decision;
        let Ok(plan) = d.selected() else { return };
        builds::run(plan, custom, |p| {
            self.build = p.name.into();
            self.best = d.rank_with_defiance(p, defiance).ok().flatten();
            self.hint = if self.best.is_none() {
                self.reroll
                    .and_then(|(rolls, cost)| d.reroll(p, rolls, cost))
            } else {
                None
            };
        });
    }
    pub fn message(&self) -> String {
        if let Some(a) = &self.best {
            format!("{}   /   {}\n{}", self.build, a.title, a.reason)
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
            Kind::Shop => "Charon’s shop",
        }
    }
    pub fn detail(&self, i: usize) -> String {
        let d = &self.decision;
        let o = &d.options[i];
        let mut tags = vec![];
        if !o.rarity.is_empty() {
            tags.push(o.rarity.clone());
        }
        if let Some(cost) = self.health_costs.get(i).copied().flatten() {
            tags.push(format!("{cost} HP"));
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
        } else if self.best.as_ref().is_some_and(|a| a.index == i) {
            tags.push("Build pick".into());
        }
        tags.join("  ·  ")
    }
}
#[cfg(any(target_os = "macos", test))]
mod stream;
#[cfg(target_os = "macos")]
pub use stream::*;
