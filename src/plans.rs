//! Original build priorities. Each row is an ordered group of alternatives.
pub struct Plan {
    pub key: &'static str,
    pub name: &'static str,
    pub weapon: &'static str,
    pub aspect: &'static str,
    pub play: &'static str,
    pub goals: &'static [Goal],
    pub hammers: &'static [&'static str],
    pub duo: Option<(&'static str, &'static str, &'static str)>,
}
pub struct Goal(pub &'static str, pub &'static [&'static str]);
const GAIN: Goal = Goal(
    "Recover Magick for the next channel",
    &[
        "HeraManaBoon",
        "ZeusManaBoon",
        "ApolloManaBoon",
        "DemeterManaBoon",
    ],
);
pub const PLANS: &[Plan] = &[
    Plan {
        key: "storm",
        name: "Glorious Disaster",
        weapon: "WeaponStaffSwing",
        aspect: "StaffSelfHitAspect",
        play: "Drop an Ω Cast where the enemy will stay. Step away while Momus repeats your cast. Save Magick for the next channel.",
        goals: &[
            Goal("Add Apollo’s Ω Cast burst", &["ApolloExCastBoon"]),
            Goal(
                "Meet the Zeus requirement",
                &[
                    "ZeusCastBoon",
                    "ZeusWeaponBoon",
                    "ZeusSpecialBoon",
                    "ZeusSprintBoon",
                ],
            ),
            GAIN,
            Goal(
                "Reach targets at range",
                &["CastAnywhereBoon", "CastProjectileBoon"],
            ),
        ],
        hammers: &["StaffExAoETrait", "StaffExHealTrait"],
        duo: Some(("ApolloSecondStageCastBoon", "Apollo", "Zeus")),
    },
    Plan {
        key: "moon",
        name: "Moonshot",
        weapon: "WeaponStaffSwing",
        aspect: "BaseStaffAspect",
        play: "Stay close enough for Flutter Flourish. Alternate quick Specials with charged shots when you have room.",
        goals: &[
            Goal(
                "Power up close-range Specials",
                &["AphroditeSpecialBoon", "ApolloSpecialBoon"],
            ),
            GAIN,
            Goal(
                "Keep targets in reach",
                &["DemeterCastBoon", "AphroditeCastBoon"],
            ),
            Goal("Speed up repeat shots", &["HermesSpecialBoon"]),
        ],
        hammers: &[
            "StaffTripleShotTrait",
            "StaffFastSpecialTrait",
            "StaffSecondStageTrait",
        ],
        duo: None,
    },
    Plan {
        key: "pan",
        name: "Scorching Knives",
        weapon: "WeaponDagger",
        aspect: "DaggerHomingThrowAspect",
        play: "Catch targets in your Cast, then charge an Ω Special so the blades converge. Refresh the circle before firing again.",
        goals: &[
            Goal("Apply Scorch with each volley", &["HestiaSpecialBoon"]),
            Goal(
                "Hold targets in the circle",
                &["DemeterCastBoon", "ApolloCastBoon", "HeraCastBoon"],
            ),
            GAIN,
            Goal(
                "Scale repeated fire hits",
                &["BurnStackBoon", "FireballManaSpecialBoon"],
            ),
        ],
        hammers: &[
            "DaggerSpecialReturnTrait",
            "DaggerChargeStageSkipTrait",
            "DaggerSpecialFanTrait",
        ],
        duo: None,
    },
    Plan {
        key: "moros",
        name: "Witchfire",
        weapon: "WeaponTorch",
        aspect: "TorchDetonateAspect",
        play: "Keep an Ω Special orbiting. Feed Attacks into the orbit to detonate them near enemies. Recast before the orbit expires.",
        goals: &[
            Goal("Spread Hitch with the orbit", &["HeraSpecialBoon"]),
            Goal(
                "Strengthen detonations",
                &["ApolloWeaponBoon", "AphroditeWeaponBoon", "HeraWeaponBoon"],
            ),
            GAIN,
            Goal(
                "Group foes for detonations",
                &["AphroditeCastBoon", "DemeterCastBoon"],
            ),
        ],
        hammers: &[
            "TorchExSpecialCountTrait",
            "TorchSpecialImpactTrait",
            "TorchSpecialSpeedTrait",
        ],
        duo: None,
    },
    Plan {
        key: "charon",
        name: "Ferryman",
        weapon: "WeaponAxe",
        aspect: "AxeArmCastAspect",
        play: "Place a Cast. Strike the circle with your Ω Special to detonate it from a safe distance.",
        goals: &[
            Goal("Set up Geyser Spout", &["PoseidonCastBoon"]),
            Goal(
                "Enhance the detonation",
                &["PoseidonExCastBoon", "ApolloExCastBoon"],
            ),
            GAIN,
            Goal(
                "Boost the triggering Special",
                &[
                    "ApolloSpecialBoon",
                    "HeraSpecialBoon",
                    "AphroditeSpecialBoon",
                ],
            ),
        ],
        hammers: &["AxeChargedSpecialTrait", "AxeSecondStageTrait"],
        duo: None,
    },
    Plan {
        key: "reap",
        name: "Death Spiral",
        weapon: "WeaponAxe",
        aspect: "AxePerfectCriticalAspect",
        play: "Build Mortality with safe hits. Spin through openings with Ω Attack, then dash out before the retaliation.",
        goals: &[
            Goal(
                "Scale heavy close-range hits",
                &["AphroditeWeaponBoon", "ApolloWeaponBoon", "HeraWeaponBoon"],
            ),
            GAIN,
            Goal(
                "Protect the channel",
                &["DemeterCastBoon", "AphroditeCastBoon"],
            ),
            Goal("Fit more hits into openings", &["HermesWeaponBoon"]),
        ],
        hammers: &[
            "AxeSpinSpeedTrait",
            "AxeFreeSpinTrait",
            "AxeRangedWhirlwindTrait",
        ],
        duo: None,
    },
    Plan {
        key: "medea",
        name: "Thunderhead",
        weapon: "WeaponLob",
        aspect: "LobCloseAttackAspect",
        play: "Load skulls, then Special through enemies. Apply Blitz on contact and use the skull explosions to trigger it.",
        goals: &[
            Goal("Apply Blitz on entry", &["ZeusSpecialBoon"]),
            Goal(
                "Trigger Blitz with the payload",
                &["AphroditeWeaponBoon", "ApolloWeaponBoon", "HeraWeaponBoon"],
            ),
            Goal(
                "Control the landing zone",
                &["DemeterCastBoon", "HeraCastBoon"],
            ),
            Goal("Add chain lightning", &["FocusLightningBoon"]),
        ],
        hammers: &[
            "LobSturdySpecialTrait",
            "LobStraightShotTrait",
            "LobPulseAmmoTrait",
        ],
        duo: None,
    },
    Plan {
        key: "steam",
        name: "Scalding Vapor",
        weapon: "WeaponSuit",
        aspect: "BaseSuitAspect",
        play: "Catch foes in Tidal Ring and fire Hestia rockets into the circle. Once the Duo appears, keep refreshing Froth and fire.",
        goals: &[
            Goal(
                "Get a Froth source",
                &["PoseidonCastBoon", "PoseidonStatusBoon"],
            ),
            Goal(
                "Add Hestia fire",
                &[
                    "HestiaSpecialBoon",
                    "HestiaWeaponBoon",
                    "HestiaSprintBoon",
                    "HestiaCastBoon",
                    "FireballManaSpecialBoon",
                    "CastProjectileBoon",
                ],
            ),
            Goal("Add waves to rapid punches", &["PoseidonWeaponBoon"]),
            GAIN,
        ],
        hammers: &[
            "SuitAttackSpeedTrait",
            "SuitSpecialAutoTrait",
            "SuitSpecialStartUpTrait",
        ],
        duo: Some(("SteamBoon", "Poseidon", "Hestia")),
    },
    Plan {
        key: "circe",
        name: "Twin Circles",
        weapon: "WeaponStaffSwing",
        aspect: "StaffClearCastAspect",
        play: "Set two Casts across the enemy’s path. Overlap them under a stationary target and stay inside for Magick recovery with Lucid Gain.",
        goals: &[
            Goal(
                "Damage foes in both circles",
                &[
                    "ZeusCastBoon",
                    "DemeterCastBoon",
                    "ApolloCastBoon",
                    "HestiaCastBoon",
                ],
            ),
            Goal(
                "Recover while casting",
                &["ApolloManaBoon", "HeraManaBoon", "ZeusManaBoon"],
            ),
            Goal(
                "Add an Ω Cast burst",
                &["ApolloExCastBoon", "PoseidonExCastBoon"],
            ),
            Goal("Cover more ground", &["ApolloCastAreaBoon", "CastNovaBoon"]),
        ],
        hammers: &["StaffTripleShotTrait", "StaffExAoETrait"],
        duo: None,
    },
    Plan {
        key: "glory",
        name: "Glory Drive",
        weapon: "WeaponLob",
        aspect: "LobImpulseAspect",
        play: "Fire skulls to fill Glory. Spend it on a charged Special through the crowd, then circle back for ammunition.",
        goals: &[
            Goal(
                "Build Glory with heavy hits",
                &[
                    "HephaestusWeaponBoon",
                    "AphroditeWeaponBoon",
                    "ApolloWeaponBoon",
                ],
            ),
            Goal(
                "Boost the drive",
                &[
                    "AphroditeSpecialBoon",
                    "ApolloSpecialBoon",
                    "HeraSpecialBoon",
                ],
            ),
            GAIN,
            Goal(
                "Cluster the targets",
                &["AphroditeCastBoon", "DemeterCastBoon"],
            ),
        ],
        hammers: &[
            "LobInOutSpecialExTrait",
            "LobPulseAmmoCollectTrait",
            "LobSturdySpecialTrait",
        ],
        duo: None,
    },
    Plan {
        key: "array",
        name: "Full Salvo",
        weapon: "WeaponLob",
        aspect: "LobAmmoBoostAspect",
        play: "Throw a short volley and use your Special to sweep up the skulls. Aim to hit several targets on each pass.",
        goals: &[
            Goal(
                "Scale each skull impact",
                &["AphroditeWeaponBoon", "HeraWeaponBoon", "ApolloWeaponBoon"],
            ),
            Goal(
                "Deal damage on retrieval",
                &["ZeusSpecialBoon", "HephaestusSpecialBoon"],
            ),
            Goal(
                "Keep the return path clear",
                &["DemeterCastBoon", "HeraCastBoon"],
            ),
            GAIN,
        ],
        hammers: &["LobAmmoTrait", "LobPulseAmmoTrait", "LobStraightShotTrait"],
        duo: None,
    },
    Plan {
        key: "eos",
        name: "Daybreak",
        weapon: "WeaponTorch",
        aspect: "TorchSprintRecallAspect",
        play: "Bring out Daybreaker with an Ω Attack. Send Specials through the pack while your second flame is active.",
        goals: &[
            Goal("Spread Blitz with Specials", &["ZeusSpecialBoon"]),
            GAIN,
            Goal(
                "Power the supporting flame",
                &["ApolloWeaponBoon", "HeraWeaponBoon", "HephaestusWeaponBoon"],
            ),
            Goal("Strike twice with lightning", &["DoubleBoltBoon"]),
        ],
        hammers: &[
            "TorchAttackSpeedTrait",
            "TorchSpecialSpeedTrait",
            "TorchExSpecialCountTrait",
        ],
        duo: None,
    },
    Plan {
        key: "helix",
        name: "Fire Dance",
        weapon: "WeaponTorch",
        aspect: "TorchSpecialDurationAspect",
        play: "Stack orbiting flames before approaching. Move through groups while the orbits last, then rebuild them from safety.",
        goals: &[
            Goal(
                "Spread damage on contact",
                &[
                    "HeraSpecialBoon",
                    "PoseidonSpecialBoon",
                    "HestiaSpecialBoon",
                ],
            ),
            GAIN,
            Goal(
                "Trap foes in the orbit",
                &["DemeterCastBoon", "AphroditeCastBoon"],
            ),
            Goal(
                "Press the attack from range",
                &["ZeusWeaponBoon", "ApolloWeaponBoon"],
            ),
        ],
        hammers: &[
            "TorchExSpecialCountTrait",
            "TorchSpecialSpeedTrait",
            "TorchSpecialImpactTrait",
        ],
        duo: None,
    },
    Plan {
        key: "shadow",
        name: "Backstab",
        weapon: "WeaponDagger",
        aspect: "DaggerBackstabAspect",
        play: "Use the Ω Attack to get behind a target. Finish a short flurry, then leave before it turns.",
        goals: &[
            Goal(
                "Reward fast backstabs",
                &[
                    "PoseidonWeaponBoon",
                    "AphroditeWeaponBoon",
                    "HestiaWeaponBoon",
                ],
            ),
            Goal(
                "Hold enemies in place",
                &["DemeterCastBoon", "ApolloCastBoon"],
            ),
            Goal("Accelerate the flurry", &["HermesWeaponBoon"]),
            GAIN,
        ],
        hammers: &[
            "DaggerBackstabTrait",
            "DaggerRapidAttackTrait",
            "DaggerFinalHitTrait",
        ],
        duo: None,
    },
    Plan {
        key: "chop",
        name: "Heavy Harvest",
        weapon: "WeaponAxe",
        aspect: "AxeRecoveryAspect",
        play: "Keep targets in your Cast while you finish the heavy Attack sequence. Start a spin from a safe distance against groups.",
        goals: &[
            Goal(
                "Multiply the large base hit",
                &["AphroditeWeaponBoon", "ApolloWeaponBoon", "HeraWeaponBoon"],
            ),
            Goal(
                "Protect the slow finisher",
                &["DemeterCastBoon", "AphroditeCastBoon"],
            ),
            Goal("Shorten the wind-up", &["HermesWeaponBoon"]),
            GAIN,
        ],
        hammers: &[
            "AxeAttackRecoveryTrait",
            "AxeMassiveThirdStrikeTrait",
            "AxeSpinSpeedTrait",
        ],
        duo: None,
    },
];
pub fn weapon(id: &str) -> &str {
    match id {
        "WeaponStaffSwing" => "Witch’s Staff",
        "WeaponDagger" => "Sister Blades",
        "WeaponAxe" => "Moonstone Axe",
        "WeaponTorch" => "Umbral Flames",
        "WeaponLob" => "Argent Skull",
        "WeaponSuit" => "Black Coat",
        _ => "Unknown weapon",
    }
}
pub fn aspect(id: &str) -> &str {
    match id {
        "BaseStaffAspect"
        | "BaseSuitAspect"
        | "DaggerBackstabAspect"
        | "AxeRecoveryAspect"
        | "LobAmmoBoostAspect"
        | "TorchSpecialDurationAspect" => "Melinoë",
        "StaffSelfHitAspect" => "Momus",
        "StaffClearCastAspect" => "Circe",
        "StaffRaiseDeadAspect" => "Anubis",
        "DaggerHomingThrowAspect" => "Pan",
        "DaggerBlockAspect" => "Artemis",
        "DaggerTripleAspect" => "Morrigan",
        "AxePerfectCriticalAspect" => "Thanatos",
        "AxeArmCastAspect" => "Charon",
        "AxeRallyAspect" => "Nergal",
        "SuitHexAspect" => "Selene",
        "SuitComboAspect" => "Shiva",
        "SuitMarkCritAspect" => "Nyx",
        "LobGunAspect" => "Hel",
        "LobCloseAttackAspect" => "Medea",
        "LobImpulseAspect" => "Persephone",
        "TorchDetonateAspect" => "Moros",
        "TorchSprintRecallAspect" => "Eos",
        "TorchAutofireAspect" => "Supay",
        _ => "Unknown aspect",
    }
}
pub fn god(id: &str) -> Option<&'static str> {
    match id {
        "FireballManaSpecialBoon" | "BurnStackBoon" | "CastProjectileBoon" => Some("Hestia"),
        "CastNovaBoon" => Some("Demeter"),
        "DoubleBoltBoon" | "FocusLightningBoon" | "CastAnywhereBoon" => Some("Zeus"),
        _ => [
            "Apollo",
            "Zeus",
            "Aphrodite",
            "Hera",
            "Hestia",
            "Poseidon",
            "Demeter",
            "Hephaestus",
            "Ares",
            "Hermes",
        ]
        .into_iter()
        .find(|g| id.starts_with(g)),
    }
}
pub fn label(id: &str) -> String {
    let name = match id {
        "TrialUpgrade" => "Chaos",
        "HermesUpgrade" => "Hermes",
        "RoomMoneyDrop" => "Gold",
        "HadesAndPersephoneKeepsake" => "Jeweled Pom",
        "RarifyKeepsake" => "Calling Card",
        "ReserveManaHitShieldBoon" => "Snow Queen",
        "PlantHealthBoon" => "Plentiful Forage",
        "TorchEnhancedAttackTrait" => "Inverted Blaze",
        "MoneyMultiplierBoon" => "Quick Buck",
        "HermesCastDiscountBoon" => "Winner’s Circle",
        "ZeusManaBoltBoon" => "Power Surge",
        "ManaCostume" => "Azure Dress",
        "IncomeCostume" => "Gilded Dress",
        "CastDamageCostume" => "Fuchsia Dress",
        _ if id.starts_with("NPC_") => return id.split('_').nth(1).unwrap_or("Visitor").into(),
        "ApolloCastAreaBoon" => "Super Nova",
        "CastNovaBoon" => "Arctic Gale",
        "DoubleBoltBoon" => "Double Strike",
        "LobInOutSpecialExTrait" => "Twisting Crash",
        "LobPulseAmmoCollectTrait" => "Possessed Array",
        "LobAmmoTrait" => "Bolstered Array",
        "TorchAttackSpeedTrait" => "Furious Blaze",
        "DaggerBackstabTrait" => "Skulking Onslaught",
        "DaggerRapidAttackTrait" => "Rapid Onslaught",
        "DaggerFinalHitTrait" => "Wicked Onslaught",
        "AxeAttackRecoveryTrait" => "Rapid Hack",
        "AxeMassiveThirdStrikeTrait" => "Executioner's Chop",
        "ApolloExCastBoon" => "Prominence Flare",
        "ApolloSecondStageCastBoon" => "Glorious Disaster",
        "SteamBoon" => "Scalding Vapor",
        "FireballManaSpecialBoon" => "Controlled Burn",
        "BurnStackBoon" => "Pyro Technique",
        "CastProjectileBoon" => "Glowing Coal",
        "CastAnywhereBoon" => "Lightning Lance",
        "PoseidonStatusBoon" => "Slippery Slope",
        "PoseidonExCastBoon" => "Geyser Spout",
        "FocusLightningBoon" => "Static Shock",
        "StaffExAoETrait" => "Cross Cataclysm",
        "StaffExHealTrait" => "Vampiric Cataclysm",
        "StaffTripleShotTrait" => "Dual Moonshot",
        "StaffFastSpecialTrait" => "Rapid Moonshot",
        "StaffSecondStageTrait" => "Giga Moonburst",
        "DaggerSpecialReturnTrait" => "Reaper Knives",
        "DaggerChargeStageSkipTrait" => "Sudden Flurry",
        "DaggerSpecialFanTrait" => "Hidden Knives",
        "TorchExSpecialCountTrait" => "Hidden Helix",
        "TorchSpecialImpactTrait" => "Enduring Coil",
        "TorchSpecialSpeedTrait" => "Clean Coil",
        "AxeChargedSpecialTrait" => "Sudden Cleaver",
        "AxeSecondStageTrait" => "Giga Cleaver",
        "AxeSpinSpeedTrait" => "Furious Whirlwind",
        "AxeFreeSpinTrait" => "Psychic Whirlwind",
        "AxeRangedWhirlwindTrait" => "Seething Marauder",
        "LobSturdySpecialTrait" => "Colossus Driver",
        "LobStraightShotTrait" => "Boosted Ignition",
        "LobPulseAmmoTrait" => "Volatile Array",
        "SuitAttackSpeedTrait" => "Rapid Frame",
        "SuitSpecialAutoTrait" => "Launcher Frame",
        "SuitSpecialStartUpTrait" => "Furious Rockets",
        "HermesSpecialBoon" => "Racing Thoughts",
        "HermesWeaponBoon" => "Nimble Limbs",
        "MaxHealthDrop" => "Centaur Heart",
        "MaxManaDrop" => "Soul Tonic",
        "WeaponUpgrade" => "Daedalus Hammer",
        "StackUpgrade" => "Pom of Power",
        "MoneyDrop" => "Gold",
        "Shop" => "Shop",
        _ => {
            for (g, names) in [
                (
                    "Apollo",
                    [
                        "Nova Strike",
                        "Nova Flourish",
                        "Solar Ring",
                        "Blinding Rush",
                        "Lucid Gain",
                    ],
                ),
                (
                    "Zeus",
                    [
                        "Heaven Strike",
                        "Heaven Flourish",
                        "Storm Ring",
                        "Thunder Rush",
                        "Ionic Gain",
                    ],
                ),
                (
                    "Poseidon",
                    [
                        "Wave Strike",
                        "Wave Flourish",
                        "Tidal Ring",
                        "Breaker Rush",
                        "Flood Gain",
                    ],
                ),
                (
                    "Hestia",
                    [
                        "Flame Strike",
                        "Flame Flourish",
                        "Smolder Ring",
                        "Heat Rush",
                        "Cardio Gain",
                    ],
                ),
                (
                    "Hera",
                    [
                        "Sworn Strike",
                        "Sworn Flourish",
                        "Engagement Ring",
                        "Nexus Rush",
                        "Born Gain",
                    ],
                ),
                (
                    "Demeter",
                    [
                        "Ice Strike",
                        "Ice Flourish",
                        "Arctic Ring",
                        "Frigid Rush",
                        "Tranquil Gain",
                    ],
                ),
                (
                    "Aphrodite",
                    [
                        "Flutter Strike",
                        "Flutter Flourish",
                        "Rapture Ring",
                        "Passion Rush",
                        "Glamour Gain",
                    ],
                ),
                (
                    "Hephaestus",
                    [
                        "Volcanic Strike",
                        "Volcanic Flourish",
                        "Anvil Ring",
                        "Smithy Rush",
                        "Tough Gain",
                    ],
                ),
                (
                    "Ares",
                    [
                        "Vicious Strike",
                        "Vicious Flourish",
                        "Sword Ring",
                        "Stabbing Rush",
                        "Grisly Gain",
                    ],
                ),
            ] {
                if let Some(t) = id.strip_prefix(g) {
                    if t == "Upgrade" {
                        return g.into();
                    }
                    if let Some(i) = [
                        "WeaponBoon",
                        "SpecialBoon",
                        "CastBoon",
                        "SprintBoon",
                        "ManaBoon",
                    ]
                    .iter()
                    .position(|k| *k == t)
                    {
                        return names[i].into();
                    }
                }
            }
            let mut s = String::new();
            for c in id
                .trim_end_matches("Boon")
                .trim_end_matches("Trait")
                .chars()
            {
                if c.is_uppercase() && !s.is_empty() {
                    s.push(' ')
                }
                s.push(c)
            }
            return s;
        }
    };
    name.into()
}
pub fn goal_slot(id: &str) -> Option<&'static str> {
    let g = god(id)?;
    if g == "Hermes" {
        return None;
    }
    match id.strip_prefix(g)? {
        "WeaponBoon" => Some("Weapon"),
        "SpecialBoon" => Some("Special"),
        "CastBoon" => Some("Cast"),
        "SprintBoon" => Some("Sprint"),
        "ManaBoon" => Some("Mana"),
        _ => None,
    }
}
