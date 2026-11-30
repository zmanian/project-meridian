use serde::{Deserialize, Serialize};
use tactical::{BodyKind, StarClass, SystemLayout};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LeaderRole {
    Director,
    ChiefScientist,
    HighAdmiral,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Leader {
    pub id: u32,
    pub name: String,
    pub role: LeaderRole,
    pub portrait: String,
    pub level: u32,
    pub xp: u32,
    pub trait_name: String,
    pub trait_desc: String,
}

impl Leader {
    pub fn add_xp(&mut self, amount: u32) -> bool {
        self.xp += amount;
        let needed = self.level * 50;
        if self.xp >= needed {
            self.xp -= needed;
            self.level += 1;
            return true;
        }
        false
    }
}

pub fn default_terran_leaders() -> Vec<Leader> {
    vec![
        Leader {
            id: 1,
            name: "Director Elena Vance".into(),
            role: LeaderRole::Director,
            portrait: "/portraits/terran_director.jpg".into(),
            level: 1,
            xp: 0,
            trait_name: "Logistics Savant".into(),
            trait_desc: "+10% Energy & Minerals empire-wide (+5% per level).".into(),
        },
        Leader {
            id: 2,
            name: "Dr. Aris Thorne".into(),
            role: LeaderRole::ChiefScientist,
            portrait: "/portraits/chief_scientist.jpg".into(),
            level: 1,
            xp: 0,
            trait_name: "Xeno-Archaeologist".into(),
            trait_desc: "+25% Survey & Anomaly research rewards.".into(),
        },
        Leader {
            id: 3,
            name: "High Admiral Marcus Kael".into(),
            role: LeaderRole::HighAdmiral,
            portrait: "/portraits/high_admiral.jpg".into(),
            level: 1,
            xp: 0,
            trait_name: "Orbital Tactician".into(),
            trait_desc: "+1 Fleet Attack at Level 2+ & tactical combat XP.".into(),
        },
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnomalyChoice {
    pub id: String,
    pub label: String,
    pub reward_summary: String,
    pub minerals: f64,
    pub energy: f64,
    pub alloys: f64,
    pub research: f64,
    pub unity: f64,
    pub exotics: f64,
    pub grants_precursor_clue: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnomalyEvent {
    pub id: u32,
    pub system_id: u32,
    pub system_name: String,
    pub title: String,
    pub description: String,
    pub portrait: String,
    pub choices: Vec<AnomalyChoice>,
    pub resolved: bool,
}

pub fn generate_anomaly_for_system(
    id: u32,
    system_id: u32,
    system_name: &str,
    layout: &SystemLayout,
) -> AnomalyEvent {
    let has_gas_giant = layout.bodies.iter().any(|b| b.kind == BodyKind::GasGiant);
    let has_multi_moon = layout.bodies.iter().any(|b| b.moons >= 2);

    if layout.star_class == StarClass::NeutronStar {
        AnomalyEvent {
            id,
            system_id,
            system_name: system_name.into(),
            title: "Neutron Pulse Derelict".into(),
            description: format!(
                "Dr. Thorne's survey sweeps in {} detected a precursor research barge locked in the Neutron Star's magnetic shear.",
                system_name
            ),
            portrait: "/portraits/chief_scientist.jpg".into(),
            choices: vec![
                AnomalyChoice {
                    id: "extract".into(),
                    label: "Harvest Exotic Core".into(),
                    reward_summary: "+4 Exotics, +30 Energy".into(),
                    minerals: 0.0,
                    energy: 30.0,
                    alloys: 0.0,
                    research: 0.0,
                    unity: 0.0,
                    exotics: 4.0,
                    grants_precursor_clue: false,
                },
                AnomalyChoice {
                    id: "study".into(),
                    label: "Decode Pulsar Telemetry".into(),
                    reward_summary: "+35 Research, +15 Unity, +1 Precursor Clue".into(),
                    minerals: 0.0,
                    energy: 0.0,
                    alloys: 0.0,
                    research: 35.0,
                    unity: 15.0,
                    exotics: 0.0,
                    grants_precursor_clue: true,
                },
            ],
            resolved: false,
        }
    } else if has_multi_moon {
        AnomalyEvent {
            id,
            system_id,
            system_name: system_name.into(),
            title: "Lunar Precursor Vault".into(),
            description: format!(
                "Beneath the tidal-locked moons of {}, orbital radar uncovered an intact subterranean vault humming with dormant power.",
                system_name
            ),
            portrait: "/portraits/chief_scientist.jpg".into(),
            choices: vec![
                AnomalyChoice {
                    id: "salvage".into(),
                    label: "Extract Alloy Reserves".into(),
                    reward_summary: "+45 Alloys, +2 Exotics".into(),
                    minerals: 0.0,
                    energy: 0.0,
                    alloys: 45.0,
                    research: 0.0,
                    unity: 0.0,
                    exotics: 2.0,
                    grants_precursor_clue: false,
                },
                AnomalyChoice {
                    id: "archive".into(),
                    label: "Preserve Vault Archives".into(),
                    reward_summary: "+30 Unity, +25 Research, +1 Precursor Clue".into(),
                    minerals: 0.0,
                    energy: 0.0,
                    alloys: 0.0,
                    research: 25.0,
                    unity: 30.0,
                    exotics: 0.0,
                    grants_precursor_clue: true,
                },
            ],
            resolved: false,
        }
    } else if has_gas_giant {
        AnomalyEvent {
            id,
            system_id,
            system_name: system_name.into(),
            title: "Jovian Atmospheric Spire".into(),
            description: format!(
                "A floating buoy station drifts in the upper atmosphere of {}'s Gas Giant, broadcasting ancient slingshot trajectories.",
                system_name
            ),
            portrait: "/portraits/chief_scientist.jpg".into(),
            choices: vec![
                AnomalyChoice {
                    id: "siphon".into(),
                    label: "Siphon Fuel & Alloys".into(),
                    reward_summary: "+55 Energy, +30 Alloys".into(),
                    minerals: 0.0,
                    energy: 55.0,
                    alloys: 30.0,
                    research: 0.0,
                    unity: 0.0,
                    exotics: 0.0,
                    grants_precursor_clue: false,
                },
                AnomalyChoice {
                    id: "map".into(),
                    label: "Download Slingshot Telemetry".into(),
                    reward_summary: "+30 Research, +20 Unity, +1 Precursor Clue".into(),
                    minerals: 0.0,
                    energy: 0.0,
                    alloys: 0.0,
                    research: 30.0,
                    unity: 20.0,
                    exotics: 0.0,
                    grants_precursor_clue: true,
                },
            ],
            resolved: false,
        }
    } else {
        AnomalyEvent {
            id,
            system_id,
            system_name: system_name.into(),
            title: "Ancient Listening Relay".into(),
            description: format!(
                "Your Survey Wing intercepted a faint hyperlane beacon orbiting {}—a relic of a long-vanished starfaring polity.",
                system_name
            ),
            portrait: "/portraits/chief_scientist.jpg".into(),
            choices: vec![
                AnomalyChoice {
                    id: "dismantle".into(),
                    label: "Salvage Relay Hull".into(),
                    reward_summary: "+50 Minerals, +25 Alloys".into(),
                    minerals: 50.0,
                    energy: 0.0,
                    alloys: 25.0,
                    research: 0.0,
                    unity: 0.0,
                    exotics: 0.0,
                    grants_precursor_clue: false,
                },
                AnomalyChoice {
                    id: "decode".into(),
                    label: "Decode Star Charts".into(),
                    reward_summary: "+25 Research, +20 Unity, +1 Precursor Clue".into(),
                    minerals: 0.0,
                    energy: 0.0,
                    alloys: 0.0,
                    research: 25.0,
                    unity: 20.0,
                    exotics: 0.0,
                    grants_precursor_clue: true,
                },
            ],
            resolved: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EdictKind {
    FoundryOverdrive,
    ResearchGrants,
    SurveyThrusters,
    EmergencyReconstruction,
    PrecursorTriumph,
}

impl EdictKind {
    pub fn unity_cost(self) -> f64 {
        match self {
            EdictKind::FoundryOverdrive | EdictKind::ResearchGrants => 25.0,
            EdictKind::SurveyThrusters | EdictKind::EmergencyReconstruction => 20.0,
            EdictKind::PrecursorTriumph => 40.0,
        }
    }

    pub fn duration_ticks(self) -> u32 {
        match self {
            EdictKind::EmergencyReconstruction => 15,
            EdictKind::SurveyThrusters | EdictKind::PrecursorTriumph => 20,
            _ => 18,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            EdictKind::FoundryOverdrive => "Foundry Overdrive (+35% Alloys)",
            EdictKind::ResearchGrants => "Research Grants (+35% Research)",
            EdictKind::SurveyThrusters => "Survey Thrusters (+45% Fleet Speed)",
            EdictKind::EmergencyReconstruction => "Emergency Reconstruction (2x Repair)",
            EdictKind::PrecursorTriumph => "Precursor Relic Triumph (+25% All Output)",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveBoost {
    pub kind: EdictKind,
    pub ticks_remaining: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Quest {
    pub id: String,
    pub title: String,
    pub description: String,
    pub progress: u32,
    pub target: u32,
    pub reward_summary: String,
    pub completed: bool,
    pub claimed: bool,
}

pub fn initial_quests() -> Vec<Quest> {
    vec![
        Quest {
            id: "frontier_expansion".into(),
            title: "Second Sunrise".into(),
            description: "Survey uncharted stars and colonize a second world to expand your economic base.".into(),
            progress: 0,
            target: 2,
            reward_summary: "+60 Minerals, +40 Alloys, +25 Unity".into(),
            completed: false,
            claimed: false,
        },
        Quest {
            id: "precursor_chain".into(),
            title: "Echoes of the Precursors".into(),
            description: "Uncover 3 Precursor Clues by studying orbital anomalies across the galaxy.".into(),
            progress: 0,
            target: 3,
            reward_summary: "Unlocks Precursor Relic Triumph + 6 Exotics + 50 Unity".into(),
            completed: false,
            claimed: false,
        },
        Quest {
            id: "first_contact_protocol".into(),
            title: "Voices in the Dark".into(),
            description: "Explore the hyperlane frontier to establish First Contact with an alien civilization.".into(),
            progress: 0,
            target: 1,
            reward_summary: "+40 Unity, +35 Research".into(),
            completed: false,
            claimed: false,
        },
        Quest {
            id: "ascension_trial".into(),
            title: "Threshold of Apotheosis".into(),
            description: "Unlock an Empire Ascension Path (Psionic, Synthetic, Bio-Mastery, or Voidborn).".into(),
            progress: 0,
            target: 1,
            reward_summary: "+50 Unity, +5 Exotics".into(),
            completed: false,
            claimed: false,
        },
    ]
}
