use crate::{
    advisor::{Decision, Kind, apply},
    model::Offer,
    plans::PLANS,
};
use anyhow::{Context, Result, ensure};
use serde::Serialize;
use serde_json::Value;
use std::{io::Read, path::Path};
#[derive(Default, Serialize)]
pub struct Audit {
    records: usize,
    matching: usize,
    menus: usize,
    options: usize,
    matched_menus: usize,
    advice: usize,
    same_pick: usize,
    forks: usize,
    ranked_forks: usize,
}
impl Audit {
    pub fn add(&mut self, path: &Path) -> Result<()> {
        let r: Value = serde_json::from_reader(std::fs::File::open(path)?.take(8 * 1024 * 1024))?;
        ensure!(r["recordVersion"] == 1, "expected Run Planner v1");
        let aspect = &r["loadout"]["aspect"]["name"];
        let plan = PLANS.iter().find(|p| p.aspect == aspect);
        self.records += 1;
        self.matching += usize::from(plan.is_some());
        let mut d = Decision {
            plan: plan.map_or("", |p| p.key).into(),
            ..Default::default()
        };
        for room in r["rooms"].as_array().context("missing rooms")? {
            for screen in room["traitScreens"].as_array().into_iter().flatten() {
                let giver = screen["giver"].as_str().context("no giver")?;
                d.kind = kind(giver);
                d.options = serde_json::from_value(screen["options"].clone())?;
                self.menus += 1;
                self.options += d.options.len();
                if plan.is_none() {
                    continue;
                }
                self.matched_menus += 1;
                if let Some(a) = d.rank()? {
                    let o = &d.options[a.index];
                    ensure!(!o.blocked, "ranked a blocked row");
                    self.advice += 1;
                    self.same_pick += usize::from(o.chosen == Some(true));
                }
                let chosen: Vec<_> = d
                    .options
                    .iter()
                    .filter(|o| o.chosen == Some(true))
                    .collect();
                if let [o] = chosen.as_slice() {
                    apply(&mut d.held, o)
                }
            }
            let Some(doors) = room["doors"].as_array() else {
                continue;
            };
            if plan.is_none() || doors.len() < 2 {
                continue;
            }
            self.forks += 1;
            d.kind = Kind::Door;
            d.options = doors
                .iter()
                .map(|door| {
                    let reward = &door["reward"];
                    Offer::new(
                        reward["lootName"]
                            .as_str()
                            .or(reward["type"].as_str())
                            .unwrap_or("Unknown"),
                    )
                })
                .collect();
            self.ranked_forks += usize::from(d.rank()?.is_some());
        }
        Ok(())
    }
}
pub fn kind(giver: &str) -> Kind {
    if giver.starts_with("StackUpgrade") {
        Kind::Pom
    } else if giver == "WeaponUpgrade" {
        Kind::Hammer
    } else {
        Kind::Boon
    }
}
