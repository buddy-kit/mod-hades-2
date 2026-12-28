//! Forecasts are relative to damage already observed at menu open.
use super::{Decision, Kind, has};
use crate::{
    combat::{Combat, Counts, breakdown},
    model::Offer,
    plans::goal_slot,
};

#[derive(Default)]
pub struct Impact {
    pub points: i32,
    pub detail: String,
    pub reason: String,
}

type Shares = std::collections::BTreeMap<&'static str, f64>;

fn shares(counts: &Counts) -> Shares {
    let total: f64 = counts.values().sum();
    breakdown(counts)
        .into_iter()
        .map(|(k, n)| (k, n / total))
        .collect()
}

struct Model<'a> {
    run: &'a Combat,
    full: Shares,
    recent: Option<Shares>,
    risk: i32,
}

pub fn assess(
    d: &Decision,
    c: Option<&Combat>,
    recent: Option<&Counts>,
    lives: Option<[u32; 2]>,
) -> Vec<Impact> {
    let Some(run) = c.filter(|c| c.valid()) else {
        return vec![];
    };
    if !matches!(d.kind, Kind::Boon | Kind::Hammer | Kind::Pom) {
        return vec![];
    }
    let mut risk = 0;
    if let Some([hp, max]) = d.health.filter(|[_, max]| *max > 0) {
        let hp = hp.saturating_add(run.armor.unwrap_or_default());
        risk = if hp <= max / 3 {
            70
        } else if hp <= max / 2 {
            33
        } else {
            0
        };
        if hp < max && run.damage().is_some_and(|n| n >= f64::from(max)) {
            risk += 8
        }
    }
    if matches!(lives, Some([0, _])) {
        risk += 24
    }
    let model = Model {
        run,
        full: shares(&run.dealt),
        recent: recent.map(shares),
        risk,
    };
    d.options
        .iter()
        .map(|o| model.row(d, o).unwrap_or_default())
        .collect()
}

impl Model<'_> {
    fn weight(&self, groups: &[&str]) -> f64 {
        let sum = |m: &Shares| groups.iter().filter_map(|&g| m.get(g)).sum::<f64>();
        let full = sum(&self.full);
        self.recent
            .as_ref()
            .map_or(full, |counts| 0.7 * sum(counts) + 0.3 * full)
    }
    fn row(&self, d: &Decision, o: &Offer) -> Option<Impact> {
        if o.blocked {
            return None;
        }
        let id = o.id.as_str();
        let held = |id| has(&d.held, id);
        let slot = goal_slot(id);
        // The new slot's value alone cannot price a swap.
        if o.replaces.is_some()
            || (d.kind == Kind::Boon
                && slot.is_some()
                && d.held.iter().any(|k| goal_slot(k) == slot))
        {
            return None;
        }
        let attack = self.weight(&["Attack", "Ω Attack"]);
        let special = self.weight(&["Special", "Ω Special"]);
        let cast = self.weight(&["Cast"]);
        let blasts = self.weight(&["Hephaestus blasts"]);
        let explosions = self.weight(&["Moros blasts"]);
        let basis = if self.recent.is_some() {
            "weighted"
        } else {
            "recorded"
        };
        let pct = |n: f64| format!("{:.0}%", n * 100.);
        let impact = |points, detail: String, reason: String| {
            Some(Impact {
                points,
                detail,
                reason,
            })
        };
        let affinity = |source: &str, f: f64| {
            if f <= 0. {
                return None;
            }
            impact(
                10 + (f * 95.) as i32,
                format!("{} {source}", pct(f)),
                format!("{source} accounts for {} of {basis} damage.", pct(f)),
            )
        };
        let tier = match o.rarity.as_str() {
            "Rare" => 1,
            "Epic" => 2,
            "Heroic" => 3,
            _ => 0,
        };
        let protect = |points: i32, text: String| {
            if self.risk == 0
                && self.run.total() < 300.
                && self.run.damage().unwrap_or_default() == 0.
            {
                return None;
            }
            let reason = if self.risk >= 60 {
                "Low reserves. Prioritize protection."
            } else {
                "Adds protection for upcoming fights."
            };
            impact(points + self.risk + tier * 2, text, reason.into())
        };
        let event = |k: &str| self.run.session.as_ref()?.get(k).copied();
        if d.kind == Kind::Pom {
            if !held(id) {
                return None;
            }
            let (name, f) = match id {
                "ZeusWeaponBoon" | "ZeusSpecialBoon" => ("Blitz", self.weight(&["Blitz"])),
                "HephaestusWeaponBoon" | "HephaestusSpecialBoon" => ("blasts", blasts),
                "SupportingFireBoon" => ("arrows", self.weight(&["Supporting Fire"])),
                "ZeusManaBoltBoon" => ("Power Surge", self.weight(&["Power Surge"])),
                _ => match slot? {
                    "Weapon" => ("Attack", attack),
                    "Special" => ("Special", special),
                    "Cast" => ("Cast", cast),
                    _ => return None,
                },
            };
            return affinity(name, f);
        }
        if held(id) {
            return None;
        }
        match id {
            "ManaToHealthBoon" => {
                let max = self.run.max_mana.filter(|m| *m > 0)?;
                let hp = (f64::from(max) * (0.20 + 0.05 * f64::from(tier))).round() as i32;
                return protect(20 + hp.min(50), format!("~+{hp} max HP"));
            }
            "HeavyArmorBoon" => return protect(52, format!("+{} Armor", 50 + 25 * tier)),
            "ArmorBoon" => return protect(36, format!("+{} Armor/room · Prime 30", 10 + 5 * tier)),
            "EncounterStartDefenseBuffBoon" => return protect(30, "Temporary Armor".into()),
            "ReserveManaHitShieldBoon" => return protect(50, "Block 1 hit/room · Prime".into()),
            "HephaestusManaBoon" => {
                let shave = 1 + tier;
                let saved = self
                    .run
                    .session
                    .as_ref()
                    .and_then(|s| s.get(&format!("Shave{shave}")));
                let detail = match saved {
                    Some(hp) => format!("~{hp:.0} HP saved on past hits"),
                    None => format!("−{shave} per hit · Magick"),
                };
                return protect(
                    32 + saved.copied().unwrap_or_default().min(45.) as i32,
                    detail,
                );
            }
            "DodgeChanceBoon" => return protect(25, "Dodge per boon".into()),
            _ => (),
        }
        // No projections from a few training hits.
        if self.run.total() < 300. {
            return None;
        }
        let direct = |name: &str, f: f64| {
            let bonus = f64::from(o.bonus_permille?) / 1000.;
            if f <= 0. {
                return None;
            }
            let sampled = event(&format!("{name}Samples")).is_some_and(|n| n >= 5.);
            let close = id.starts_with("Aphrodite") && !held("AllCloseBoon");
            let ratio = if close {
                if !sampled {
                    return affinity(name, f);
                }
                Some(event(&format!("{name}Close")).unwrap_or_default())
                    .zip(event(&format!("{name}Ranged")))
            } else if sampled {
                event(&format!("{name}Base")).zip(event(name))
            } else {
                None
            };
            let (factor, caption, reason) = match ratio {
                Some((base, total)) if total > 0. && base <= total => (
                    base / total,
                    "estimated total",
                    if close {
                        "Includes observed range and stacking."
                    } else {
                        "Includes observed stacking."
                    },
                ),
                _ if close => return affinity(name, f),
                _ => (1., "before stacking", "Direct hits only, before stacking."),
            };
            let gain = f * bonus * factor;
            impact(
                15 + (gain * 360.).min(110.) as i32,
                format!("~+{:.1}% {caption}", 100. * gain),
                format!("{name} is {} of {basis} damage. {reason}", pct(f)),
            )
        };
        match id {
            "AphroditeWeaponBoon"
            | "ApolloWeaponBoon"
            | "HeraWeaponBoon"
            | "DemeterWeaponBoon"
            | "TorchMoveSpeedTrait"
                if o.bonus_permille.is_some() =>
            {
                direct("Attack", attack)
            }
            "AphroditeSpecialBoon"
            | "ApolloSpecialBoon"
            | "HeraSpecialBoon"
            | "DemeterSpecialBoon"
                if o.bonus_permille.is_some() =>
            {
                direct("Special", special)
            }
            "MassiveDamageBoon" if event("BlastHits").is_some_and(|n| n > 0.) => {
                let hits = event("BlastHits")?;
                let added = 75 + 25 * tier;
                impact(
                    30 + (blasts * 175.) as i32,
                    format!("+{added} base per blast hit"),
                    format!(
                        "{hits:.0} blast hits observed. About {:.0} extra base damage at that pace.",
                        hits * f64::from(added)
                    ),
                )
            }
            "MassiveKnockupBoon" | "MassiveDamageBoon" => affinity("blasts", blasts),
            "DoubleBoltBoon" => affinity("lightning", self.weight(&["Blitz", "Power Surge"])),
            "TorchExSpecialCountTrait" | "TorchSpecialSpeedTrait" | "TorchSpecialImpactTrait"
                if explosions > 0. =>
            {
                impact(
                    35 + (explosions * 100.) as i32,
                    format!("{} Moros blasts", pct(explosions)),
                    "Orbiting flames trigger your Moros blasts.".into(),
                )
            }
            "TorchDiscountExAttackTrait" => affinity("Ω Attack", self.weight(&["Ω Attack"])),
            "TorchAttackSpeedTrait" | "TorchMoveSpeedTrait" | "TorchSpinAttackTrait" => {
                affinity("Attack", attack)
            }
            "HermesWeaponBoon" => affinity("non-Ω", self.weight(&["Attack", "Special"])),
            "SupportingFireBoon" if attack + special > 0.0 => {
                let hits = self
                    .run
                    .fired
                    .as_ref()?
                    .iter()
                    .filter(|(k, _)| {
                        k.starts_with("Weapon")
                            && !matches!(k.as_str(), "WeaponBlink" | "WeaponSprint" | "WeaponCast")
                    })
                    .map(|(_, v)| v)
                    .sum::<f64>();
                if hits < 10. {
                    return None;
                }
                impact(
                    20 + ((attack + special) * 70.) as i32,
                    "Arrows on weapon hits".into(),
                    format!(
                        "Attack and Special supply {} of {basis} damage.",
                        pct(attack + special)
                    ),
                )
            }
            "ZeusManaBoltBoon" if event("Spent").is_some_and(|n| n > 0.) => {
                let spent = event("Spent")?;
                impact(
                    28 + (spent / 4.).min(60.) as i32,
                    "Lightning on spend".into(),
                    format!("{spent:.0} Magick used this session. Spending can trigger lightning."),
                )
            }
            "ZeusManaBoltBoon" | "DashOmegaBuffBoon" => {
                affinity("Ω moves", self.weight(&["Ω Attack", "Ω Special"]))
            }
            "MissingHealthCritBoon" if d.health.is_some_and(|[h, m]| h < m / 2) => impact(
                32,
                "Low HP bonus".into(),
                "Missing health improves your odds.".into(),
            ),
            _ => match slot? {
                "Mana"
                    if self
                        .run
                        .mana
                        .zip(self.run.available_mana.or(self.run.max_mana))
                        .is_some_and(|(m, max)| max > 0 && m <= max / 4) =>
                {
                    impact(
                        64,
                        "Low Magick".into(),
                        "Regain Magick to sustain Ω moves.".into(),
                    )
                }
                "Weapon" => affinity("Attack", attack),
                "Special" => affinity("Special", special),
                "Cast" => affinity("Cast", cast),
                "Sprint"
                    if matches!(
                        id,
                        "AresSprintBoon" | "HephaestusSprintBoon" | "ZeusSprintBoon"
                    ) =>
                {
                    let key = "WeaponBlink";
                    let n = *self.run.fired.as_ref()?.get(key)?;
                    if n < 5. {
                        return None;
                    }
                    let action = "dashes";
                    impact(
                        12 + (n / 4.).min(36.) as i32,
                        format!("{n:.0} {action}"),
                        format!("Uses your frequent {action}."),
                    )
                }
                _ => None,
            },
        }
    }
}
