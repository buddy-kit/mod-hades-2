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
        "FocusLightningBoon" | "CastAnywhereBoon" => Some("Zeus"),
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
