pub mod narrative;
pub mod story;
pub mod tech;

use narrative::{
    default_terran_leaders, generate_anomaly_for_system, initial_quests, ActiveBoost, AnomalyEvent,
    EdictKind, Leader, LeaderRole, Quest,
};
use story::{
    chapter_1_gravity_well, chapter_2_dark_forest, chapter_3_minds_and_technocore,
    chapter_4_excession_and_subliming, ChronicleEntry, StoryChapter,
};

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};
use tactical::{
    BattleMode, BattleOutcome, BodyKind, DefenseDoctrine, FleetBlueprint, FleetStructure,
    MilitaryDoctrine, StandingDoctrine, SystemLayout, TacticalAction, TacticalError, TacticalState,
    Team, UnitClass, WeaponDoctrine,
};
use tech::{find_tech, tech_catalog, AscensionPath, TechDef, TechDomain};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SimError {
    #[error("empire {0} not found")]
    EmpireNotFound(u32),
    #[error("planet {0} not found")]
    PlanetNotFound(u32),
    #[error("fleet {0} not found")]
    FleetNotFound(u32),
    #[error("battle {0} not found")]
    BattleNotFound(u32),
    #[error("not authorized for this entity")]
    Unauthorized,
    #[error("insufficient resources: need {0}")]
    InsufficientResources(String),
    #[error("invalid action: {0}")]
    InvalidAction(String),
    #[error("tactical error: {0}")]
    Tactical(#[from] TacticalError),
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct Resources {
    pub energy: f64,
    pub minerals: f64,
    pub organics: f64,
    pub alloys: f64,
    pub research: f64,
    pub unity: f64,
    pub exotics: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlanetTrait {
    TectonicRich,  // +25% Minerals
    AncientRelics, // +25% Research
    HighGForge,    // +20% Alloys
    LushBiosphere, // +25% Organics
    ExoticVeins,   // +1.0 Exotics/tick
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DistrictType {
    Generator,
    Mining,
    Agriculture,
    Foundry,
    ResearchSpire,
    Habitation,
}

impl DistrictType {
    pub fn mineral_cost(self) -> f64 {
        match self {
            DistrictType::Generator | DistrictType::Mining | DistrictType::Agriculture => 30.0,
            DistrictType::Habitation => 35.0,
            DistrictType::Foundry | DistrictType::ResearchSpire => 45.0,
        }
    }

    pub fn build_ticks(self) -> u32 {
        match self {
            DistrictType::Foundry | DistrictType::ResearchSpire => 6,
            _ => 4,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GovernorPolicy {
    Manual,
    Balanced,
    ForgeWorld,
    ResearchSpire,
    Extraction,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MindTrait {
    Eccentric,          // +20% Research on this world
    BenevolentHub,      // 2x Devastation recovery & +15% Unity
    QuietlyBelligerent, // +20% Alloys on this world
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AntagonistDoctrine {
    Balanced,
    IdiranCrusader,  // Fanatical ground resilience (+2 HP) & 50% slower War Exhaustion
    AffrontBully,    // Aggressive raider & subjugation demander
    AzadStratocracy, // High-tech hierarchy vulnerable to Cultural Hegemony soft subjugation
    FallenKeeper,    // Dormant Ancient Ascendancy
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StarbaseLevel {
    None,
    Outpost,
    Starport,
    CitadelBastion,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FleetOrder {
    Idle,
    GuardChokepoint,
    Blockade,
    Patrol,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingCovertOp {
    pub id: u32,
    pub target_empire_id: u32,
    pub op: SpecialCircumstancesOp,
    pub ticks_remaining: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpecialCircumstancesOp {
    SabotageShields,
    SophonDisruption,
    CulturalHegemony,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InvasionDoctrine {
    CombinedArms,   // 2x Infantry, 1x Armor, 1x SiegeArtillery (+ Specialist if Ascended)
    SiegeBreaker,   // 2x SiegeArtillery, 2x Armor (cracks Strongpoints, higher devastation)
    SurgicalStrike, // 2x Infantry, 1x Armor, 1x Specialist (snipes Shield Gen, lower devastation)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShipBuildOrder {
    pub class: UnitClass,
    pub ticks_remaining: u32,
    pub total_ticks: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Planet {
    pub id: u32,
    pub system_id: u32,
    pub name: String,
    pub owner_id: Option<u32>,
    pub traits: Vec<PlanetTrait>,
    pub max_districts: u32,
    pub districts: HashMap<DistrictType, u32>,
    pub governor: GovernorPolicy,
    pub build_queue: Vec<DistrictType>,
    pub build_progress: u32,
    pub ship_queue: Vec<ShipBuildOrder>,
    pub devastation: f64, // 0..100; reduces planetary economic output up to -75%
    pub population: f64,  // Grows from Organics; scales district efficiency
    pub stability: f64,   // 0..100; affected by Devastation, Organics, Hub Minds
    pub supply_connected: bool, // False if enemy fleets blockade hyperlane to Capital (-35% output)
    pub is_orbital: bool, // Constructible Culture-style ring-band Orbital habitat
    pub mind_name: Option<String>,
    pub mind_trait: Option<MindTrait>,
    pub shields_sabotaged: bool,
}

impl Planet {
    pub fn total_districts(&self) -> u32 {
        self.districts.values().sum()
    }

    pub fn district_count(&self, dt: DistrictType) -> u32 {
        self.districts.get(&dt).copied().unwrap_or(0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EmpireArchetype {
    Standard,
    StagnantAscendancy,
    AwakenedEmpire,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ZoneOfThought {
    SlowCore,     // +15% Minerals & fortified planetary economy
    MiddleBeyond, // Balanced frontier
    OuterBeyond,  // +20% Research & Exotic anomalies (Vinge's Beyond)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StarSystem {
    pub id: u32,
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub owner_id: Option<u32>,
    pub hyperlanes: Vec<u32>,
    pub planet_ids: Vec<u32>,
    pub has_exotics: bool,
    pub hidden_until_precursor: bool,
    pub zone: ZoneOfThought,
    pub starbase: StarbaseLevel,
    pub layout: SystemLayout,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fleet {
    pub id: u32,
    pub name: String,
    pub owner_id: u32,
    pub system_id: u32,
    pub path: Vec<u32>,
    pub travel_progress: f64,
    pub units: Vec<UnitClass>,
    pub doctrine: StandingDoctrine,
    pub order: FleetOrder,
    pub locked_battle_id: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WarGoal {
    ClaimSystems,
    Subjugate,
    Humiliate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PeaceKind {
    StatusQuo,
    EnforceDemands,
    Surrender,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RelationState {
    Neutral,
    Allied,
    AtWar {
        initiator_id: u32,
        goal: WarGoal,
        exhaustion_a: f64,
        exhaustion_b: f64,
    },
    Vassal {
        overlord_id: u32,
        vassal_id: u32,
        tribute_rate: f64,
        loyalty: f64, // 0..100; drops if over-taxed (>25%); rebellion at 0!
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiplomaticRelation {
    pub empire_a: u32,
    pub empire_b: u32,
    pub opinion: i32, // -100..+100
    pub state: RelationState,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Empire {
    pub id: u32,
    pub name: String,
    pub color: String,
    pub is_ai: bool,
    pub archetype: EmpireArchetype,
    pub doctrine: AntagonistDoctrine,
    pub research_disrupted_ticks: u32,
    pub resources: Resources,
    pub net_income: Resources,
    pub unlocked_techs: HashSet<String>,
    pub active_astro: Option<String>,
    pub progress_astro: f64,
    pub active_ind: Option<String>,
    pub progress_ind: f64,
    pub active_soc: Option<String>,
    pub progress_soc: f64,
    pub empire_size: u32,
    pub admin_cap: u32,
    pub sprawl_penalty_pct: f64,
    pub ascension: AscensionPath,
    pub ascension_tier: u8,
    pub fleet_structure: FleetStructure,
    pub weapon_doctrine: WeaponDoctrine,
    pub defense_doctrine: DefenseDoctrine,
    pub doctrine_locked: bool,
    pub doctrine_refit_ticks: u32,
    pub explored_systems: HashSet<u32>,
    pub surveyed_systems: HashSet<u32>,
    pub discovered_empires: HashSet<u32>,
    pub portrait: String,
    pub leaders: Vec<Leader>,
    pub active_boosts: Vec<ActiveBoost>,
    pub anomalies: Vec<AnomalyEvent>,
    pub quests: Vec<Quest>,
    pub precursor_relic_unlocked: bool,
    pub story_chapters: Vec<StoryChapter>,
    pub chronicle: Vec<ChronicleEntry>,
    pub story_flags: HashSet<String>,
    pub pending_ops: Vec<PendingCovertOp>,
}

impl Empire {
    pub fn has_tech(&self, id: &str) -> bool {
        self.unlocked_techs.contains(id)
    }

    pub fn has_any_active_tech(&self) -> bool {
        self.active_astro.is_some() || self.active_ind.is_some() || self.active_soc.is_some()
    }

    pub fn add_bonus_research(&mut self, amount: f64) {
        let active_slots = [
            self.active_astro.is_some(),
            self.active_ind.is_some(),
            self.active_soc.is_some(),
        ]
        .into_iter()
        .filter(|&b| b)
        .count();
        if active_slots == 0 {
            return;
        }
        let share = amount / active_slots as f64;
        if self.active_astro.is_some() {
            self.progress_astro += share;
        }
        if self.active_ind.is_some() {
            self.progress_ind += share;
        }
        if self.active_soc.is_some() {
            self.progress_soc += share;
        }
    }

    pub fn sprawl_cost_multiplier(&self) -> f64 {
        1.0 + (self.sprawl_penalty_pct / 100.0)
    }

    /// Counts unlocked Post-Ascension Tier 5 Supremacy technologies.
    pub fn post_ascension_tech_count(&self) -> u8 {
        const POST_ASCENSION_IDS: &[&str] = &[
            "gridfire_capacitors",
            "subliming_harmonics",
            "beyond_physics_mastery",
            "omega_point_theory",
            "singularity_reactors",
            "excession_interface",
            "dyson_sphere_engineering",
            "singularity_forges",
            "culture_gsv_hulls",
            "living_metal_armor",
            "mega_orbital_rings",
            "matter_transmutation",
            "mind_substrate_upload",
            "post_scarcity_utopia",
            "galactic_hegemony",
            "shroud_conduit",
            "effector_warfare",
            "transcendent_diplomacy",
        ];
        POST_ASCENSION_IDS
            .iter()
            .filter(|id| self.unlocked_techs.contains(**id))
            .count() as u8
    }

    pub fn military_doctrine(&self) -> MilitaryDoctrine {
        MilitaryDoctrine {
            structure: self.fleet_structure,
            weapon: self.weapon_doctrine,
            defense: self.defense_doctrine,
            ascension_tier: self.ascension_tier,
            post_ascension_techs: self.post_ascension_tech_count(),
            refitting: self.doctrine_refit_ticks > 0,
        }
    }

    pub fn has_boost(&self, kind: EdictKind) -> bool {
        self.active_boosts.iter().any(|b| b.kind == kind && b.ticks_remaining > 0)
    }

    pub fn leader_level(&self, role: LeaderRole) -> u32 {
        self.leaders
            .iter()
            .find(|l| l.role == role)
            .map(|l| l.level)
            .unwrap_or(0)
    }

    pub fn tech_attack_bonus(&self) -> i32 {
        let mut bonus = 0;
        if self.has_tech("rail_ballistics") {
            bonus += 1;
        }
        if self.has_tech("zero_point_reactors") {
            bonus += 1;
        }
        if self.has_tech("quantum_targeting") {
            bonus += 1;
        }
        if self.has_tech("dark_matter_drives") {
            bonus += 1;
        }
        if self.has_tech("displacer_optics") {
            bonus += 1;
        }
        if self.has_tech("gridfire_capacitors") {
            bonus += 2;
        }
        if self.has_tech("beyond_physics_mastery") {
            bonus += 1;
        }
        if self.has_tech("subliming_harmonics") {
            bonus += 2;
        }
        if self.leader_level(LeaderRole::HighAdmiral) >= 2 {
            bonus += 1;
        }
        if self.story_flags.contains("doctrine_swordholder") {
            bonus += 1;
        }
        if self.story_flags.contains("excession_guardian") {
            bonus += 2;
        }
        if self.ascension_tier >= 2
            && matches!(self.ascension, AscensionPath::Psionic | AscensionPath::Voidborn)
        {
            bonus += 1;
        }
        if self.ascension_tier >= 3 {
            bonus += 1;
        }
        bonus
    }

    pub fn tech_hp_bonus(&self) -> i32 {
        let mut bonus = 0;
        if self.has_tech("nanocomposite_hulls") {
            bonus += 2;
        }
        if self.has_tech("living_metal_armor") {
            bonus += 3;
        }
        if self.has_tech("planetary_ecumenopolis") {
            bonus += 2;
        }
        if self.has_tech("subliming_harmonics") {
            bonus += 2;
        }
        if self.ascension == AscensionPath::BioMastery {
            bonus += match self.ascension_tier {
                1 => 2,
                2 => 3,
                3 => 5,
                _ => 0,
            };
        } else if self.ascension == AscensionPath::Synthetic && self.ascension_tier >= 2 {
            bonus += if self.ascension_tier >= 3 { 3 } else { 2 };
        } else if self.ascension_tier >= 3 {
            bonus += 2;
        }
        if self.story_flags.contains("excession_guardian") {
            bonus += 2;
        }
        bonus
    }

    pub fn can_ascend(&self) -> bool {
        self.ascension == AscensionPath::None
            && (self.has_tech("ascension_gateway") || self.resources.unity >= 260.0)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DigestEntry {
    pub tick: u64,
    pub category: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum GameCommand {
    SetPaused(bool),
    SetSpeed(u32), // 1, 2, 4
    SetGovernor {
        empire_id: u32,
        planet_id: u32,
        policy: GovernorPolicy,
    },
    QueueDistrict {
        empire_id: u32,
        planet_id: u32,
        district: DistrictType,
    },
    SelectTech {
        empire_id: u32,
        tech_id: String,
    },
    ChooseAscension {
        empire_id: u32,
        path: AscensionPath,
    },
    AdvanceAscensionTier {
        empire_id: u32,
    },
    ColonizePlanet {
        empire_id: u32,
        planet_id: u32,
    },
    BuildShip {
        empire_id: u32,
        planet_id: u32,
        class: UnitClass,
    },
    MoveFleet {
        empire_id: u32,
        fleet_id: u32,
        target_system_id: u32,
    },
    SetFleetDoctrine {
        empire_id: u32,
        fleet_id: u32,
        doctrine: StandingDoctrine,
    },
    CommitMilitaryDoctrine {
        empire_id: u32,
        structure: FleetStructure,
        weapon: WeaponDoctrine,
        defense: DefenseDoctrine,
    },
    DeclareWar {
        empire_id: u32,
        target_empire_id: u32,
        goal: WarGoal,
    },
    FormAlliance {
        empire_id: u32,
        target_empire_id: u32,
    },
    DemandSubjugation {
        empire_id: u32,
        target_empire_id: u32,
    },
    ProposePeace {
        empire_id: u32,
        target_empire_id: u32,
        kind: PeaceKind,
    },
    TacticalMove {
        empire_id: u32,
        battle_id: u32,
        action: TacticalAction,
    },
    AutoResolveBattle {
        empire_id: u32,
        battle_id: u32,
    },
    InvadePlanet {
        empire_id: u32,
        planet_id: u32,
        #[serde(default)]
        loadout: Option<InvasionDoctrine>,
    },
    RepairPlanet {
        empire_id: u32,
        planet_id: u32,
    },
    ResolveAnomaly {
        empire_id: u32,
        anomaly_id: u32,
        choice_id: String,
    },
    ActivateEdict {
        empire_id: u32,
        edict: EdictKind,
    },
    ClaimQuest {
        empire_id: u32,
        quest_id: String,
    },
    PetitionFallenEmpire {
        empire_id: u32,
        target_empire_id: u32,
    },
    CommissionMind {
        empire_id: u32,
        planet_id: u32,
    },
    ConstructOrbital {
        empire_id: u32,
        system_id: u32,
    },
    RunSpecialCircumstances {
        empire_id: u32,
        target_empire_id: u32,
        op: SpecialCircumstancesOp,
    },
    ResolveStoryChapter {
        empire_id: u32,
        chapter_id: String,
        choice_id: String,
    },
    UpgradeStarbase {
        empire_id: u32,
        system_id: u32,
    },
    SetVassalTribute {
        empire_id: u32,
        target_empire_id: u32,
        tribute_rate: f64,
    },
    SetFleetOrder {
        empire_id: u32,
        fleet_id: u32,
        order: FleetOrder,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GalaxyState {
    pub tick: u64,
    pub paused: bool,
    pub speed: u32,
    pub pause_on_battle: bool,
    pub systems: Vec<StarSystem>,
    pub planets: Vec<Planet>,
    pub empires: Vec<Empire>,
    pub fleets: Vec<Fleet>,
    pub relations: Vec<DiplomaticRelation>,
    pub active_battles: Vec<TacticalState>,
    pub digest: Vec<DigestEntry>,
    pub next_fleet_id: u32,
    pub next_battle_id: u32,
    pub next_anomaly_id: u32,
}

impl GalaxyState {
    pub fn new_vertical_slice() -> Self {
        Self::new_with_seed(20261129)
    }

    pub fn new_with_seed(seed: u64) -> Self {
        let mut state = Self {
            tick: 1,
            paused: false,
            speed: 1,
            pause_on_battle: true,
            systems: vec![],
            planets: vec![],
            empires: vec![],
            fleets: vec![],
            relations: vec![],
            active_battles: vec![],
            digest: vec![DigestEntry {
                tick: 1,
                category: "Opening".into(),
                message: "Year 2200: Terran Directorate reaches FTL! 1) Optimize Terra Nova, 2) Select your first Tech, 3) Survey neighboring star systems.".into(),
            }],
            next_fleet_id: 10,
            next_battle_id: 1,
            next_anomaly_id: 1,
        };

        // 5 Empires — Terran (Player), Vaelor (Idiran), Aurelian (Azad), Krell (Affront), Echelon (Fallen)
        state.empires = vec![
            Empire {
                id: 1,
                name: "Terran Directorate".into(),
                color: "#38bdf8".into(),
                is_ai: false,
                archetype: EmpireArchetype::Standard,
                doctrine: AntagonistDoctrine::Balanced,
                research_disrupted_ticks: 0,
                resources: Resources {
                    energy: 120.0,
                    minerals: 140.0,
                    organics: 90.0,
                    alloys: 75.0,
                    research: 0.0,
                    unity: 45.0,
                    exotics: 4.0,
                },
                net_income: Resources::default(),
                unlocked_techs: HashSet::new(),
                active_astro: None,
                progress_astro: 0.0,
                active_ind: None,
                progress_ind: 0.0,
                active_soc: None,
                progress_soc: 0.0,
                empire_size: 12,
                admin_cap: 35,
                sprawl_penalty_pct: 0.0,
                ascension: AscensionPath::None,
                ascension_tier: 0,
                fleet_structure: FleetStructure::LineCruisers,
                weapon_doctrine: WeaponDoctrine::Energy,
                defense_doctrine: DefenseDoctrine::Shields,
                doctrine_locked: false,
                doctrine_refit_ticks: 0,
                explored_systems: HashSet::from([1]),
                surveyed_systems: HashSet::from([1]),
                discovered_empires: HashSet::new(),
                portrait: "/portraits/terran_director.jpg".into(),
                leaders: default_terran_leaders(),
                active_boosts: vec![],
                anomalies: vec![],
                quests: initial_quests(),
                precursor_relic_unlocked: false,
                story_chapters: vec![chapter_1_gravity_well()],
                chronicle: vec![ChronicleEntry {
                    tick: 1,
                    act: 1,
                    heading: "Prologue — Year 2200, Sol Prime".into(),
                    prose: "For three generations humanity lived inside Terra Nova's gravity well, listening to the static between stars. Today the first hyperlane drives ignited, and the Chronicle of the Meridian began.".into(),
                }],
                story_flags: HashSet::new(),
                pending_ops: vec![],
            },
            Empire {
                id: 2,
                name: "Vaelor Hegemony".into(),
                color: "#f43f5e".into(),
                is_ai: true,
                archetype: EmpireArchetype::Standard,
                doctrine: AntagonistDoctrine::IdiranCrusader,
                research_disrupted_ticks: 0,
                resources: Resources {
                    energy: 130.0,
                    minerals: 140.0,
                    organics: 90.0,
                    alloys: 90.0,
                    research: 0.0,
                    unity: 40.0,
                    exotics: 4.0,
                },
                net_income: Resources::default(),
                unlocked_techs: HashSet::new(),
                active_astro: Some("rail_ballistics".into()),
                progress_astro: 0.0,
                active_ind: Some("automated_foundries".into()),
                progress_ind: 0.0,
                active_soc: Some("colonial_governors".into()),
                progress_soc: 0.0,
                empire_size: 14,
                admin_cap: 35,
                sprawl_penalty_pct: 0.0,
                ascension: AscensionPath::None,
                ascension_tier: 0,
                fleet_structure: FleetStructure::CapitalTitans,
                weapon_doctrine: WeaponDoctrine::Antimatter,
                defense_doctrine: DefenseDoctrine::ReactiveArmor,
                doctrine_locked: true,
                doctrine_refit_ticks: 0,
                explored_systems: HashSet::from([34, 35]),
                surveyed_systems: HashSet::from([34, 35]),
                discovered_empires: HashSet::new(),
                portrait: "/portraits/vaelor_warlord.jpg".into(),
                leaders: vec![],
                active_boosts: vec![],
                anomalies: vec![],
                quests: vec![],
                precursor_relic_unlocked: false,
                story_chapters: vec![],
                chronicle: vec![],
                story_flags: HashSet::new(),
                pending_ops: vec![],
            },
            Empire {
                id: 3,
                name: "Aurelian Concord".into(),
                color: "#a855f7".into(),
                is_ai: true,
                archetype: EmpireArchetype::Standard,
                doctrine: AntagonistDoctrine::AzadStratocracy,
                research_disrupted_ticks: 0,
                resources: Resources {
                    energy: 140.0,
                    minerals: 130.0,
                    organics: 95.0,
                    alloys: 75.0,
                    research: 0.0,
                    unity: 55.0,
                    exotics: 5.0,
                },
                net_income: Resources::default(),
                unlocked_techs: HashSet::new(),
                active_astro: Some("orbital_telemetry".into()),
                progress_astro: 0.0,
                active_ind: Some("deep_core_mining".into()),
                progress_ind: 0.0,
                active_soc: Some("colonial_governors".into()),
                progress_soc: 0.0,
                empire_size: 14,
                admin_cap: 35,
                sprawl_penalty_pct: 0.0,
                ascension: AscensionPath::None,
                ascension_tier: 0,
                fleet_structure: FleetStructure::SwarmCarriers,
                weapon_doctrine: WeaponDoctrine::Energy,
                defense_doctrine: DefenseDoctrine::Shields,
                doctrine_locked: true,
                doctrine_refit_ticks: 0,
                explored_systems: HashSet::from([11, 12]),
                surveyed_systems: HashSet::from([11, 12]),
                discovered_empires: HashSet::new(),
                portrait: "/portraits/aurelian_archon.jpg".into(),
                leaders: vec![],
                active_boosts: vec![],
                anomalies: vec![],
                quests: vec![],
                precursor_relic_unlocked: false,
                story_chapters: vec![],
                chronicle: vec![],
                story_flags: HashSet::new(),
                pending_ops: vec![],
            },
            Empire {
                id: 4,
                name: "Krell Syndicate".into(),
                color: "#f97316".into(),
                is_ai: true,
                archetype: EmpireArchetype::Standard,
                doctrine: AntagonistDoctrine::AffrontBully,
                research_disrupted_ticks: 0,
                resources: Resources {
                    energy: 120.0,
                    minerals: 140.0,
                    organics: 85.0,
                    alloys: 95.0,
                    research: 0.0,
                    unity: 35.0,
                    exotics: 3.0,
                },
                net_income: Resources::default(),
                unlocked_techs: HashSet::new(),
                active_astro: Some("rail_ballistics".into()),
                progress_astro: 0.0,
                active_ind: Some("automated_foundries".into()),
                progress_ind: 0.0,
                active_soc: Some("bureaucratic_uplinks".into()),
                progress_soc: 0.0,
                empire_size: 14,
                admin_cap: 35,
                sprawl_penalty_pct: 0.0,
                ascension: AscensionPath::None,
                ascension_tier: 0,
                fleet_structure: FleetStructure::LineCruisers,
                weapon_doctrine: WeaponDoctrine::Missiles,
                defense_doctrine: DefenseDoctrine::PointDefense,
                doctrine_locked: true,
                doctrine_refit_ticks: 0,
                explored_systems: HashSet::from([27, 28]),
                surveyed_systems: HashSet::from([27, 28]),
                discovered_empires: HashSet::new(),
                portrait: "/portraits/vaelor_warlord.jpg".into(),
                leaders: vec![],
                active_boosts: vec![],
                anomalies: vec![],
                quests: vec![],
                precursor_relic_unlocked: false,
                story_chapters: vec![],
                chronicle: vec![],
                story_flags: HashSet::new(),
                pending_ops: vec![],
            },
            Empire {
                id: 5,
                name: "Echelon Keepers".into(),
                color: "#eab308".into(),
                is_ai: true,
                archetype: EmpireArchetype::StagnantAscendancy,
                doctrine: AntagonistDoctrine::FallenKeeper,
                research_disrupted_ticks: 0,
                resources: Resources {
                    energy: 900.0,
                    minerals: 900.0,
                    organics: 500.0,
                    alloys: 600.0,
                    research: 0.0,
                    unity: 500.0,
                    exotics: 60.0,
                },
                net_income: Resources::default(),
                unlocked_techs: HashSet::from([
                    "rail_ballistics".into(),
                    "zero_point_reactors".into(),
                    "carrier_doctrine".into(),
                    "nanocomposite_hulls".into(),
                    "living_metal_armor".into(),
                    "dreadnought_hulls".into(),
                    "gridfire_capacitors".into(),
                    "culture_gsv_hulls".into(),
                    "ascension_gateway".into(),
                ]),
                active_astro: None,
                progress_astro: 0.0,
                active_ind: None,
                progress_ind: 0.0,
                active_soc: None,
                progress_soc: 0.0,
                empire_size: 12,
                admin_cap: 100,
                sprawl_penalty_pct: 0.0,
                ascension: AscensionPath::Voidborn,
                ascension_tier: 3,
                fleet_structure: FleetStructure::CapitalTitans,
                weapon_doctrine: WeaponDoctrine::Nanotech,
                defense_doctrine: DefenseDoctrine::PhaseCloak,
                doctrine_locked: true,
                doctrine_refit_ticks: 0,
                explored_systems: HashSet::from([4]),
                surveyed_systems: HashSet::from([4]),
                discovered_empires: HashSet::new(),
                portrait: "/portraits/fallen_keeper.jpg".into(),
                leaders: vec![],
                active_boosts: vec![],
                anomalies: vec![],
                quests: vec![],
                precursor_relic_unlocked: true,
                story_chapters: vec![],
                chronicle: vec![],
                story_flags: HashSet::new(),
                pending_ops: vec![],
            },
        ];

        // 36 procedurally placed star systems in a 6x6 organic galactic web (chokepoints + Slow Core / Middle Beyond / Outer Beyond)
        let star_names = [
            "Sol Prime", "Alpha Reach", "Kestrel Rift", "Sanctum Prime", "Lyra Spire", "Aurelia Outer",
            "Centauri Forge", "Oort Bastion", "Meridian Gate", "Vega Nexus", "Aurelia", "Cygnus Crown",
            "Proxima Deep", "Taurus Drift", "Helios Crossing", "Orion Spur", "Draco Reach", "Hyperion Gate",
            "Barnard Well", "Vela Basin", "Riftward", "Cetus Hollow", "Perseus Veil", "Carina Rim",
            "Nadir Reach", "Sable Crossing", "Krell Maw", "Krell Forge", "Obsidian Gate", "Pyxis Spire",
            "Terminus", "Dune Verge", "Ashward", "Vaelor Prime", "Obsidian Crown", "Meridian Vault",
        ];

        let mut rng = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let mut next_u = || {
            rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            rng
        };

        for idx in 0..36usize {
            let id = (idx + 1) as u32;
            let row = idx / 6;
            let col = idx % 6;
            let jx = ((next_u() % 32) as f64) - 16.0;
            let jy = ((next_u() % 24) as f64) - 12.0;
            let x = (82.0 + col as f64 * 158.0 + jx).clamp(62.0, 902.0);
            let y = (68.0 + row as f64 * 90.0 + jy).clamp(52.0, 542.0);

            let owner = match id {
                1 => Some(1),
                34 | 35 => Some(2),
                11 | 12 => Some(3),
                27 | 28 => Some(4),
                4 => Some(5),
                _ => None,
            };
            let hidden = id == 36;
            let has_exotics = id == 4 || id == 36 || (next_u() % 5 == 0);
            let layout = SystemLayout::generate(star_names[idx], seed.wrapping_add(id as u64 * 7919));
            let zone = if x < 310.0 {
                ZoneOfThought::SlowCore
            } else if x >= 630.0 || y < 130.0 {
                ZoneOfThought::OuterBeyond
            } else {
                ZoneOfThought::MiddleBeyond
            };
            let starbase = match owner {
                Some(5) => StarbaseLevel::CitadelBastion,
                Some(_) => StarbaseLevel::Starport,
                None => StarbaseLevel::None,
            };

            let mut lanes = Vec::new();
            if !hidden {
                // Horizontal & vertical grid links (with occasional dropped edges for chokepoints)
                if col > 0 {
                    lanes.push((row * 6 + (col - 1) + 1) as u32);
                }
                if col < 5 && !(row == 5 && col == 4) {
                    lanes.push((row * 6 + (col + 1) + 1) as u32);
                }
                if row > 0 {
                    lanes.push(((row - 1) * 6 + col + 1) as u32);
                }
                if row < 5 && !(row == 4 && col == 5) {
                    lanes.push(((row + 1) * 6 + col + 1) as u32);
                }
            } else {
                // Hidden Precursor Vault connects to systems 30 & 35 once unsealed
                lanes.push(30);
                lanes.push(35);
            }

            state.systems.push(StarSystem {
                id,
                name: star_names[idx].into(),
                x,
                y,
                owner_id: owner,
                hyperlanes: lanes,
                planet_ids: vec![],
                has_exotics,
                hidden_until_precursor: hidden,
                zone,
                starbase,
                layout,
            });
        }

        // Core Homeworlds & Key Relic Worlds
        let planet_specs = [
            (
                1,
                1,
                "Terra Nova",
                Some(1),
                vec![PlanetTrait::LushBiosphere, PlanetTrait::AncientRelics],
                GovernorPolicy::Balanced,
                [(DistrictType::Generator, 2), (DistrictType::Mining, 2), (DistrictType::Agriculture, 1), (DistrictType::Foundry, 1), (DistrictType::ResearchSpire, 1)],
            ),
            (
                2,
                7,
                "Vulcan IV",
                None,
                vec![PlanetTrait::TectonicRich, PlanetTrait::HighGForge],
                GovernorPolicy::Manual,
                [(DistrictType::Mining, 0), (DistrictType::Foundry, 0), (DistrictType::Generator, 0), (DistrictType::Agriculture, 0), (DistrictType::ResearchSpire, 0)],
            ),
            (
                3,
                34,
                "Vaelor Hold",
                Some(2),
                vec![PlanetTrait::TectonicRich, PlanetTrait::HighGForge],
                GovernorPolicy::ForgeWorld,
                [(DistrictType::Mining, 2), (DistrictType::Foundry, 2), (DistrictType::Generator, 2), (DistrictType::Agriculture, 1), (DistrictType::ResearchSpire, 1)],
            ),
            (
                4,
                11,
                "Aurelia Sanctuary",
                Some(3),
                vec![PlanetTrait::AncientRelics, PlanetTrait::LushBiosphere],
                GovernorPolicy::ResearchSpire,
                [(DistrictType::Generator, 2), (DistrictType::Mining, 1), (DistrictType::Agriculture, 2), (DistrictType::Foundry, 1), (DistrictType::ResearchSpire, 2)],
            ),
            (
                5,
                27,
                "Krell Bastion",
                Some(4),
                vec![PlanetTrait::TectonicRich, PlanetTrait::HighGForge],
                GovernorPolicy::ForgeWorld,
                [(DistrictType::Mining, 2), (DistrictType::Foundry, 2), (DistrictType::Generator, 2), (DistrictType::Agriculture, 1), (DistrictType::ResearchSpire, 1)],
            ),
            (
                6,
                4,
                "Sanctum Eternal",
                Some(5),
                vec![PlanetTrait::AncientRelics, PlanetTrait::ExoticVeins, PlanetTrait::HighGForge],
                GovernorPolicy::Manual,
                [(DistrictType::Generator, 3), (DistrictType::Mining, 2), (DistrictType::Foundry, 3), (DistrictType::ResearchSpire, 3), (DistrictType::Agriculture, 1)],
            ),
            (
                7,
                36,
                "Aethelgard Relic World",
                None,
                vec![PlanetTrait::AncientRelics, PlanetTrait::ExoticVeins, PlanetTrait::HighGForge],
                GovernorPolicy::Manual,
                [(DistrictType::Generator, 0), (DistrictType::Mining, 0), (DistrictType::Foundry, 0), (DistrictType::ResearchSpire, 0), (DistrictType::Agriculture, 0)],
            ),
        ];

        for (pid, sid, name, owner, traits, gov, dists) in planet_specs {
            let mut map = HashMap::new();
            for (dt, cnt) in dists {
                if cnt > 0 {
                    map.insert(dt, cnt);
                }
            }
            state.planets.push(Planet {
                id: pid,
                system_id: sid,
                name: name.into(),
                owner_id: owner,
                traits,
                max_districts: 12,
                districts: map,
                governor: gov,
                build_queue: vec![],
                build_progress: 0,
                ship_queue: vec![],
                devastation: 0.0,
                population: if owner.is_some() { 10.0 } else { 2.0 },
                stability: 82.0,
                supply_connected: true,
                is_orbital: false,
                mind_name: None,
                mind_trait: None,
                shields_sabotaged: false,
            });
            if let Some(sys) = state.systems.iter_mut().find(|s| s.id == sid) {
                sys.planet_ids.push(pid);
            }
        }

        // Procedurally register colonizable frontier worlds across the 36-star galaxy!
        let mut next_pid = 8u32;
        let trait_pool = [
            PlanetTrait::TectonicRich,
            PlanetTrait::AncientRelics,
            PlanetTrait::HighGForge,
            PlanetTrait::LushBiosphere,
            PlanetTrait::ExoticVeins,
        ];
        for sys in &mut state.systems {
            if !sys.planet_ids.is_empty() {
                continue;
            }
            for (idx, body) in sys.layout.bodies.iter().enumerate() {
                if matches!(body.kind, BodyKind::Terrestrial | BodyKind::IceWorld) {
                    let t1 = trait_pool[(sys.id as usize + idx) % trait_pool.len()];
                    let traits = if body.moons >= 2 {
                        vec![t1, PlanetTrait::ExoticVeins]
                    } else {
                        vec![t1]
                    };
                    state.planets.push(Planet {
                        id: next_pid,
                        system_id: sys.id,
                        name: body.name.clone(),
                        owner_id: None,
                        traits,
                        max_districts: 10 + body.moons.min(3),
                        districts: HashMap::new(),
                        governor: GovernorPolicy::Manual,
                        build_queue: vec![],
                        build_progress: 0,
                        ship_queue: vec![],
                        devastation: 0.0,
                        population: 2.0,
                        stability: 80.0,
                        supply_connected: true,
                        is_orbital: false,
                        mind_name: None,
                        mind_trait: None,
                        shields_sabotaged: false,
                    });
                    sys.planet_ids.push(next_pid);
                    next_pid += 1;
                    break;
                }
            }
        }

        // Starting Fleets for all 5 empires
        state.fleets = vec![
            Fleet {
                id: 1,
                name: "1st Terran Survey Wing".into(),
                owner_id: 1,
                system_id: 1,
                path: vec![],
                travel_progress: 0.0,
                units: vec![UnitClass::Corvette, UnitClass::Corvette, UnitClass::Cruiser],
                doctrine: StandingDoctrine::Defensive,
                order: FleetOrder::Idle,
                locked_battle_id: None,
            },
            Fleet {
                id: 2,
                name: "Vaelor Crimson Armada".into(),
                owner_id: 2,
                system_id: 34,
                path: vec![],
                travel_progress: 0.0,
                units: vec![UnitClass::Corvette, UnitClass::Cruiser, UnitClass::Artillery],
                doctrine: StandingDoctrine::Aggressive,
                order: FleetOrder::Patrol,
                locked_battle_id: None,
            },
            Fleet {
                id: 3,
                name: "Aurelian Aegis Wing".into(),
                owner_id: 3,
                system_id: 11,
                path: vec![],
                travel_progress: 0.0,
                units: vec![UnitClass::Corvette, UnitClass::Cruiser],
                doctrine: StandingDoctrine::Defensive,
                order: FleetOrder::GuardChokepoint,
                locked_battle_id: None,
            },
            Fleet {
                id: 4,
                name: "Krell Reaver Pack".into(),
                owner_id: 4,
                system_id: 27,
                path: vec![],
                travel_progress: 0.0,
                units: vec![UnitClass::Corvette, UnitClass::Corvette, UnitClass::Cruiser],
                doctrine: StandingDoctrine::Aggressive,
                order: FleetOrder::Patrol,
                locked_battle_id: None,
            },
            Fleet {
                id: 5,
                name: "Echelon Eternal Armada".into(),
                owner_id: 5,
                system_id: 4,
                path: vec![],
                travel_progress: 0.0,
                units: vec![
                    UnitClass::Dreadnought,
                    UnitClass::Cruiser,
                    UnitClass::Cruiser,
                    UnitClass::Carrier,
                ],
                doctrine: StandingDoctrine::Defensive,
                order: FleetOrder::GuardChokepoint,
                locked_battle_id: None,
            },
        ];

        // Pairwise Diplomatic Relations with starting Opinion scores
        for a in 1..=5u32 {
            for b in (a + 1)..=5u32 {
                let start_opinion = if a == 4 || b == 4 {
                    -20 // Affront Krell Syndicate starts abrasive
                } else if a == 3 || b == 3 {
                    15 // Aurelian Concord starts polite
                } else {
                    0
                };
                state.relations.push(DiplomaticRelation {
                    empire_a: a,
                    empire_b: b,
                    opinion: start_opinion,
                    state: RelationState::Neutral,
                });
            }
        }

        state.recalculate_incomes();
        state
    }

    pub fn tech_tree() -> Vec<TechDef> {
        tech_catalog()
    }

    pub fn relation_between(&self, a: u32, b: u32) -> Option<&DiplomaticRelation> {
        self.relations
            .iter()
            .find(|r| (r.empire_a == a && r.empire_b == b) || (r.empire_a == b && r.empire_b == a))
    }

    pub fn are_at_war(&self, a: u32, b: u32) -> bool {
        if a == b {
            return false;
        }
        self.relation_between(a, b)
            .map(|r| matches!(r.state, RelationState::AtWar { .. }))
            .unwrap_or(false)
    }

    pub fn push_digest(&mut self, category: &str, message: impl Into<String>) {
        self.digest.push(DigestEntry {
            tick: self.tick,
            category: category.into(),
            message: message.into(),
        });
        if self.digest.len() > 60 {
            self.digest.remove(0);
        }
    }

    pub fn apply_command(&mut self, cmd: GameCommand) -> Result<(), SimError> {
        match cmd {
            GameCommand::SetPaused(p) => {
                self.paused = p;
            }
            GameCommand::SetSpeed(s) => {
                self.speed = s.clamp(1, 4);
            }
            GameCommand::SetGovernor {
                empire_id,
                planet_id,
                policy,
            } => {
                let planet = self
                    .planets
                    .iter_mut()
                    .find(|p| p.id == planet_id)
                    .ok_or(SimError::PlanetNotFound(planet_id))?;
                if planet.owner_id != Some(empire_id) {
                    return Err(SimError::Unauthorized);
                }
                planet.governor = policy;
                let pname = planet.name.clone();
                self.push_digest(
                    "Economy",
                    format!("Governor on {} set to {:?}.", pname, policy),
                );
            }
            GameCommand::QueueDistrict {
                empire_id,
                planet_id,
                district,
            } => {
                let cost = district.mineral_cost();
                {
                    let planet = self
                        .planets
                        .iter()
                        .find(|p| p.id == planet_id)
                        .ok_or(SimError::PlanetNotFound(planet_id))?;
                    if planet.owner_id != Some(empire_id) {
                        return Err(SimError::Unauthorized);
                    }
                    if planet.total_districts() + planet.build_queue.len() as u32
                        >= planet.max_districts
                    {
                        return Err(SimError::InvalidAction("Planet at max district capacity".into()));
                    }
                }
                let emp = self
                    .empires
                    .iter_mut()
                    .find(|e| e.id == empire_id)
                    .ok_or(SimError::EmpireNotFound(empire_id))?;
                if emp.resources.minerals < cost {
                    return Err(SimError::InsufficientResources(format!("{} Minerals", cost)));
                }
                emp.resources.minerals -= cost;
                if let Some(p) = self.planets.iter_mut().find(|p| p.id == planet_id) {
                    p.build_queue.push(district);
                }
            }
            GameCommand::SelectTech { empire_id, tech_id } => {
                let def = find_tech(&tech_id)
                    .ok_or_else(|| SimError::InvalidAction(format!("Unknown tech {}", tech_id)))?;
                let emp = self
                    .empires
                    .iter_mut()
                    .find(|e| e.id == empire_id)
                    .ok_or(SimError::EmpireNotFound(empire_id))?;
                if emp.has_tech(&tech_id) {
                    return Err(SimError::InvalidAction("Tech already researched".into()));
                }
                for pre in def.prereqs {
                    if !emp.has_tech(pre) {
                        return Err(SimError::InvalidAction(format!("Missing prerequisite {}", pre)));
                    }
                }
                match def.domain {
                    TechDomain::Astrophysics => {
                        emp.active_astro = Some(tech_id);
                        emp.progress_astro = 0.0;
                    }
                    TechDomain::Industry => {
                        emp.active_ind = Some(tech_id);
                        emp.progress_ind = 0.0;
                    }
                    TechDomain::Society => {
                        emp.active_soc = Some(tech_id);
                        emp.progress_soc = 0.0;
                    }
                }
            }
            GameCommand::ChooseAscension { empire_id, path } => {
                if path == AscensionPath::None {
                    return Err(SimError::InvalidAction("Must pick an ascension path".into()));
                }
                let emp = self
                    .empires
                    .iter_mut()
                    .find(|e| e.id == empire_id)
                    .ok_or(SimError::EmpireNotFound(empire_id))?;
                if !emp.can_ascend() {
                    return Err(SimError::InvalidAction(
                        "Requires Ascension Theory tech or 120 Unity".into(),
                    ));
                }
                emp.ascension = path;
                emp.ascension_tier = 1;
                let ename = emp.name.clone();
                self.push_digest(
                    "Ascension",
                    format!("{} embarked on {:?} Ascension (Tier I)!", ename, path),
                );
                if empire_id == 1 {
                    self.trigger_story_chapter(chapter_3_minds_and_technocore());
                }
                self.recalculate_incomes();
            }
            GameCommand::AdvanceAscensionTier { empire_id } => {
                let emp = self
                    .empires
                    .iter_mut()
                    .find(|e| e.id == empire_id)
                    .ok_or(SimError::EmpireNotFound(empire_id))?;
                if emp.ascension == AscensionPath::None || emp.ascension_tier == 0 {
                    return Err(SimError::InvalidAction("Choose an Ascension Path first".into()));
                }
                if emp.ascension_tier >= 3 {
                    return Err(SimError::InvalidAction("Already at maximum Ascension Tier III".into()));
                }
                let sprawl_mult = emp.sprawl_cost_multiplier();
                let next_tier = emp.ascension_tier + 1;
                let (base_unity, exotic_cost, req_tech) = if next_tier == 2 {
                    (240.0, 0.0, "ascension_synthesis")
                } else {
                    (420.0, 15.0, "apotheosis_protocol")
                };
                let unity_cost = (base_unity * sprawl_mult).round();
                if next_tier == 3 && !emp.has_tech(req_tech) {
                    return Err(SimError::InvalidAction(
                        "Ascension Tier III requires the Tier-4 Apotheosis Protocol technology".into(),
                    ));
                }
                if next_tier == 2 && !emp.has_tech(req_tech) && emp.resources.unity < 400.0 {
                    return Err(SimError::InvalidAction(
                        "Requires Ascension Synthesis tech (or 400 Unity)".into(),
                    ));
                }
                if emp.resources.unity < unity_cost {
                    return Err(SimError::InsufficientResources(format!("{} Unity", unity_cost)));
                }
                if emp.resources.exotics < exotic_cost {
                    return Err(SimError::InsufficientResources(format!("{} Exotics", exotic_cost)));
                }
                emp.resources.unity -= unity_cost;
                emp.resources.exotics -= exotic_cost;
                emp.ascension_tier = next_tier;
                let ename = emp.name.clone();
                let path = emp.ascension;
                self.push_digest(
                    "Ascension",
                    format!("{} ascended to {:?} Tier {}!", ename, path, next_tier),
                );
                // Reaching Ascension Tier II triggers Chapter IV (Excession); Tier III awakens Fallen Empires!
                if empire_id == 1 && next_tier >= 2 {
                    self.trigger_story_chapter(chapter_4_excession_and_subliming());
                }
                if next_tier == 3 {
                    self.awaken_fallen_empires("a younger species reached Ascension Tier III");
                }
                self.recalculate_incomes();
            }
            GameCommand::ColonizePlanet {
                empire_id,
                planet_id,
            } => {
                let (sys_id, pname) = {
                    let p = self
                        .planets
                        .iter()
                        .find(|p| p.id == planet_id)
                        .ok_or(SimError::PlanetNotFound(planet_id))?;
                    if p.owner_id.is_some() {
                        return Err(SimError::InvalidAction("Planet is already colonized".into()));
                    }
                    (p.system_id, p.name.clone())
                };
                let has_access = self
                    .systems
                    .iter()
                    .find(|s| s.id == sys_id)
                    .map(|s| s.owner_id == Some(empire_id))
                    .unwrap_or(false)
                    || self
                        .fleets
                        .iter()
                        .any(|f| f.owner_id == empire_id && f.system_id == sys_id);
                if !has_access {
                    return Err(SimError::InvalidAction(
                        "Send a fleet into this system before colonizing".into(),
                    ));
                }
                let emp = self
                    .empires
                    .iter_mut()
                    .find(|e| e.id == empire_id)
                    .ok_or(SimError::EmpireNotFound(empire_id))?;
                let mult = if emp.has_tech("frontier_charters") { 0.7 } else { 1.0 };
                let m_cost = 50.0 * mult;
                let e_cost = 30.0 * mult;
                if emp.resources.minerals < m_cost {
                    return Err(SimError::InsufficientResources(format!("{} Minerals", m_cost as u32)));
                }
                if emp.resources.energy < e_cost {
                    return Err(SimError::InsufficientResources(format!("{} Energy", e_cost as u32)));
                }
                emp.resources.minerals -= m_cost;
                emp.resources.energy -= e_cost;

                if let Some(sys) = self.systems.iter_mut().find(|s| s.id == sys_id) {
                    sys.owner_id = Some(empire_id);
                }
                if let Some(p) = self.planets.iter_mut().find(|p| p.id == planet_id) {
                    p.owner_id = Some(empire_id);
                    p.governor = GovernorPolicy::Balanced;
                    p.districts.insert(DistrictType::Generator, 1);
                    p.districts.insert(DistrictType::Mining, 1);
                }
                self.push_digest("Economy", format!("Established new colony on {}!", pname));
                self.recalculate_incomes();
            }
            GameCommand::BuildShip {
                empire_id,
                planet_id,
                class,
            } => {
                let (cost, exotic_cost, base_ticks, req_tech) = match class {
                    UnitClass::Corvette => (25.0, 0.0, 2, None),
                    UnitClass::Artillery => (40.0, 0.0, 3, Some("rail_ballistics")),
                    UnitClass::Cruiser => (45.0, 0.0, 4, None),
                    UnitClass::Carrier => (60.0, 0.0, 5, Some("carrier_doctrine")),
                    UnitClass::Dreadnought => (90.0, 4.0, 7, Some("dreadnought_hulls")),
                    UnitClass::GSV => (110.0, 6.0, 8, Some("dreadnought_hulls")),
                    _ => return Err(SimError::InvalidAction("Not a space ship class".into())),
                };
                let (system_id, planet_name) = {
                    let p = self
                        .planets
                        .iter()
                        .find(|p| p.id == planet_id)
                        .ok_or(SimError::PlanetNotFound(planet_id))?;
                    if p.owner_id != Some(empire_id) {
                        return Err(SimError::Unauthorized);
                    }
                    (p.system_id, p.name.clone())
                };
                let citadel_bonus = self
                    .systems
                    .iter()
                    .find(|s| s.id == system_id)
                    .map(|s| if s.starbase == StarbaseLevel::CitadelBastion { 1 } else { 0 })
                    .unwrap_or(0);
                let slipway_bonus = if self
                    .empires
                    .iter()
                    .find(|e| e.id == empire_id)
                    .map(|e| e.has_tech("orbital_shipyards_mk2"))
                    .unwrap_or(false)
                {
                    1
                } else {
                    0
                };
                let build_ticks = (base_ticks - citadel_bonus - slipway_bonus).max(1);

                let emp = self
                    .empires
                    .iter_mut()
                    .find(|e| e.id == empire_id)
                    .ok_or(SimError::EmpireNotFound(empire_id))?;
                if let Some(t) = req_tech {
                    if !emp.has_tech(t) {
                        return Err(SimError::InvalidAction(format!("Requires tech {}", t)));
                    }
                }
                if emp.resources.alloys < cost {
                    return Err(SimError::InsufficientResources(format!("{} Alloys", cost)));
                }
                if emp.resources.exotics < exotic_cost {
                    return Err(SimError::InsufficientResources(format!("{} Exotics", exotic_cost)));
                }
                emp.resources.alloys -= cost;
                emp.resources.exotics -= exotic_cost;

                if let Some(p) = self.planets.iter_mut().find(|p| p.id == planet_id) {
                    p.ship_queue.push(ShipBuildOrder {
                        class,
                        ticks_remaining: build_ticks,
                        total_ticks: build_ticks,
                    });
                }
                if empire_id == 1 {
                    self.push_digest(
                        "Shipyard",
                        format!("Queued {:?} at {} ({} days).", class, planet_name, build_ticks),
                    );
                }
            }
            GameCommand::MoveFleet {
                empire_id,
                fleet_id,
                target_system_id,
            } => {
                let start_sys = {
                    let f = self
                        .fleets
                        .iter()
                        .find(|f| f.id == fleet_id)
                        .ok_or(SimError::FleetNotFound(fleet_id))?;
                    if f.owner_id != empire_id {
                        return Err(SimError::Unauthorized);
                    }
                    if f.locked_battle_id.is_some() {
                        return Err(SimError::InvalidAction("Fleet is locked in tactical battle".into()));
                    }
                    f.system_id
                };
                let path = self
                    .find_path(start_sys, target_system_id)
                    .ok_or_else(|| SimError::InvalidAction("No hyperlane path".into()))?;
                if let Some(f) = self.fleets.iter_mut().find(|f| f.id == fleet_id) {
                    f.path = path;
                }
            }
            GameCommand::SetFleetDoctrine {
                empire_id,
                fleet_id,
                doctrine,
            } => {
                let f = self
                    .fleets
                    .iter_mut()
                    .find(|f| f.id == fleet_id)
                    .ok_or(SimError::FleetNotFound(fleet_id))?;
                if f.owner_id != empire_id {
                    return Err(SimError::Unauthorized);
                }
                f.doctrine = doctrine;
            }
            GameCommand::CommitMilitaryDoctrine {
                empire_id,
                structure,
                weapon,
                defense,
            } => {
                let emp = self
                    .empires
                    .iter_mut()
                    .find(|e| e.id == empire_id)
                    .ok_or(SimError::EmpireNotFound(empire_id))?;
                if !emp.doctrine_locked {
                    emp.fleet_structure = structure;
                    emp.weapon_doctrine = weapon;
                    emp.defense_doctrine = defense;
                    emp.doctrine_locked = true;
                    let ename = emp.name.clone();
                    self.push_digest(
                        "Doctrine",
                        format!(
                            "{} committed Naval Doctrine: {:?} · {:?} · {:?} (Future refits incur heavy shipyard retooling!)",
                            ename, structure, weapon, defense
                        ),
                    );
                } else {
                    if emp.doctrine_refit_ticks > 0 {
                        return Err(SimError::InvalidAction(format!(
                            "Shipyards are already mid-refit ({} days remaining)",
                            emp.doctrine_refit_ticks
                        )));
                    }
                    let mut changed = 0u32;
                    if emp.fleet_structure != structure {
                        changed += 1;
                    }
                    if emp.weapon_doctrine != weapon {
                        changed += 1;
                    }
                    if emp.defense_doctrine != defense {
                        changed += 1;
                    }
                    if changed == 0 {
                        return Err(SimError::InvalidAction("Doctrine unchanged".into()));
                    }
                    let alloy_cost = 140.0 * changed as f64;
                    let unity_cost = 100.0 * changed as f64;
                    let energy_cost = 80.0 * changed as f64;
                    if emp.resources.alloys < alloy_cost
                        || emp.resources.unity < unity_cost
                        || emp.resources.energy < energy_cost
                    {
                        return Err(SimError::InsufficientResources(format!(
                            "Doctrine Refit ({} pillar{}) requires {:.0} Alloys, {:.0} Unity, {:.0} Energy",
                            changed,
                            if changed > 1 { "s" } else { "" },
                            alloy_cost,
                            unity_cost,
                            energy_cost
                        )));
                    }
                    emp.resources.alloys -= alloy_cost;
                    emp.resources.unity -= unity_cost;
                    emp.resources.energy -= energy_cost;
                    emp.fleet_structure = structure;
                    emp.weapon_doctrine = weapon;
                    emp.defense_doctrine = defense;
                    emp.doctrine_refit_ticks = 20 + 10 * changed;
                    let ename = emp.name.clone();
                    let rticks = emp.doctrine_refit_ticks;
                    self.push_digest(
                        "Doctrine",
                        format!(
                            "{} initiated MASSIVE DOCTRINE REFIT -> {:?} · {:?} · {:?} ({} days of shipyard retooling penalty!)",
                            ename, structure, weapon, defense, rticks
                        ),
                    );
                }
            }
            GameCommand::DeclareWar {
                empire_id,
                target_empire_id,
                goal,
            } => {
                if empire_id == target_empire_id {
                    return Err(SimError::InvalidAction("Cannot declare war on self".into()));
                }
                let target_is_stagnant = self
                    .empires
                    .iter()
                    .find(|e| e.id == target_empire_id)
                    .map(|e| e.archetype == EmpireArchetype::StagnantAscendancy)
                    .unwrap_or(false);
                if target_is_stagnant {
                    self.awaken_fallen_empires("provoked by a declaration of war");
                }
                if let Some(rel) = self.relations.iter_mut().find(|r| {
                    (r.empire_a == empire_id && r.empire_b == target_empire_id)
                        || (r.empire_a == target_empire_id && r.empire_b == empire_id)
                }) {
                    rel.state = RelationState::AtWar {
                        initiator_id: empire_id,
                        goal,
                        exhaustion_a: 0.0,
                        exhaustion_b: 0.0,
                    };
                }
                self.push_digest(
                    "Diplomacy",
                    format!("War declared (Goal: {:?})!", goal),
                );
            }
            GameCommand::FormAlliance {
                empire_id,
                target_empire_id,
            } => {
                let target_is_fallen = self
                    .empires
                    .iter()
                    .find(|e| e.id == target_empire_id)
                    .map(|e| e.archetype != EmpireArchetype::Standard)
                    .unwrap_or(false);
                if target_is_fallen {
                    return Err(SimError::InvalidAction(
                        "An Ancient Ascendancy will never ally with younger species".into(),
                    ));
                }
                if let Some(rel) = self.relations.iter_mut().find(|r| {
                    (r.empire_a == empire_id && r.empire_b == target_empire_id)
                        || (r.empire_a == target_empire_id && r.empire_b == empire_id)
                }) {
                    if matches!(rel.state, RelationState::AtWar { .. }) {
                        return Err(SimError::InvalidAction("Cannot ally while at war".into()));
                    }
                    rel.state = RelationState::Allied;
                }
                self.push_digest("Diplomacy", "Defensive Alliance ratified!".to_string());
            }
            GameCommand::DemandSubjugation {
                empire_id,
                target_empire_id,
            } => {
                let has_diplo = self
                    .empires
                    .iter()
                    .find(|e| e.id == empire_id)
                    .map(|e| e.has_tech("diplomatic_corps"))
                    .unwrap_or(false);
                if !has_diplo {
                    return Err(SimError::InvalidAction("Requires Diplomatic Corps tech".into()));
                }
                let tribute = if self
                    .empires
                    .iter()
                    .find(|e| e.id == empire_id)
                    .map(|e| e.has_tech("vassal_administration"))
                    .unwrap_or(false)
                {
                    0.30
                } else {
                    0.20
                };
                if let Some(rel) = self.relations.iter_mut().find(|r| {
                    (r.empire_a == empire_id && r.empire_b == target_empire_id)
                        || (r.empire_a == target_empire_id && r.empire_b == empire_id)
                }) {
                    rel.state = RelationState::Vassal {
                        overlord_id: empire_id,
                        vassal_id: target_empire_id,
                        tribute_rate: tribute,
                        loyalty: 75.0,
                    };
                }
                self.push_digest(
                    "Diplomacy",
                    format!("Subjugation treaty signed ({}% tribute)!", (tribute * 100.0) as u32),
                );
                self.recalculate_incomes();
            }
            GameCommand::ProposePeace {
                empire_id,
                target_empire_id,
                kind,
            } => {
                let mut subjugate_target = None;
                if let Some(rel) = self.relations.iter_mut().find(|r| {
                    (r.empire_a == empire_id && r.empire_b == target_empire_id)
                        || (r.empire_a == target_empire_id && r.empire_b == empire_id)
                }) {
                    if let RelationState::AtWar { goal, .. } = rel.state {
                        if kind == PeaceKind::EnforceDemands && goal == WarGoal::Subjugate {
                            subjugate_target = Some(target_empire_id);
                            rel.state = RelationState::Vassal {
                                overlord_id: empire_id,
                                vassal_id: target_empire_id,
                                tribute_rate: 0.20,
                                loyalty: 65.0,
                            };
                        } else {
                            rel.state = RelationState::Neutral;
                        }
                    }
                }
                if subjugate_target.is_some() {
                    self.push_digest("Diplomacy", "Peace enforced: enemy empire subjugated as a Vassal!");
                } else {
                    self.push_digest("Diplomacy", format!("Peace treaty signed ({:?}).", kind));
                }
                self.recalculate_incomes();
            }
            GameCommand::TacticalMove {
                empire_id,
                battle_id,
                action,
            } => {
                let idx = self
                    .active_battles
                    .iter()
                    .position(|b| b.id == battle_id)
                    .ok_or(SimError::BattleNotFound(battle_id))?;

                let (active_empire, ai_team_is_ai, defender_doctrine) = {
                    let b = &self.active_battles[idx];
                    let active_emp = match b.active_team {
                        Team::Attacker => b.attacker_empire_id,
                        Team::Defender => b.defender_empire_id,
                    };
                    let other_emp = match b.active_team.opponent() {
                        Team::Attacker => b.attacker_empire_id,
                        Team::Defender => b.defender_empire_id,
                    };
                    let other_is_ai = self
                        .empires
                        .iter()
                        .find(|e| e.id == other_emp)
                        .map(|e| e.is_ai)
                        .unwrap_or(true);
                    (active_emp, other_is_ai, StandingDoctrine::Aggressive)
                };

                if active_empire != empire_id {
                    return Err(SimError::Unauthorized);
                }

                self.active_battles[idx].apply_action(action)?;

                // If turn switched to an AI opponent, immediately resolve the AI's tactical turn!
                if self.active_battles[idx].outcome.is_none() && ai_team_is_ai {
                    let now_emp = match self.active_battles[idx].active_team {
                        Team::Attacker => self.active_battles[idx].attacker_empire_id,
                        Team::Defender => self.active_battles[idx].defender_empire_id,
                    };
                    if now_emp != empire_id {
                        self.active_battles[idx].run_ai_turn(defender_doctrine);
                    }
                }

                if let Some(outcome) = self.active_battles[idx].outcome.clone() {
                    let bid = self.active_battles[idx].id;
                    let sid = self.active_battles[idx].system_id;
                    let pid = self.active_battles[idx].planet_id;
                    let mode = self.active_battles[idx].mode;
                    self.commit_battle_outcome(bid, sid, pid, mode, outcome);
                }
            }
            GameCommand::AutoResolveBattle {
                empire_id: _,
                battle_id,
            } => {
                let idx = self
                    .active_battles
                    .iter()
                    .position(|b| b.id == battle_id)
                    .ok_or(SimError::BattleNotFound(battle_id))?;
                let outcome = self.active_battles[idx]
                    .auto_resolve(StandingDoctrine::Aggressive, StandingDoctrine::Defensive);
                let sid = self.active_battles[idx].system_id;
                let pid = self.active_battles[idx].planet_id;
                let mode = self.active_battles[idx].mode;
                self.commit_battle_outcome(battle_id, sid, pid, mode, outcome);
            }
            GameCommand::InvadePlanet {
                empire_id,
                planet_id,
                loadout,
            } => {
                let (sys_id, planet_name, def_owner, sabotaged, is_orbital) = {
                    let p = self
                        .planets
                        .iter()
                        .find(|p| p.id == planet_id)
                        .ok_or(SimError::PlanetNotFound(planet_id))?;
                    let Some(owner) = p.owner_id else {
                        return Err(SimError::InvalidAction("Planet is unowned".into()));
                    };
                    if owner == empire_id {
                        return Err(SimError::InvalidAction("Cannot invade your own planet".into()));
                    }
                    (p.system_id, p.name.clone(), owner, p.shields_sabotaged, p.is_orbital)
                };
                if is_orbital {
                    return Err(SimError::InvalidAction(
                        "Orbitals cannot be ground-invaded—capture them via Orbital Supremacy!".into(),
                    ));
                }
                if !self.are_at_war(empire_id, def_owner) {
                    return Err(SimError::InvalidAction("Must be at war to invade planet".into()));
                }
                let has_fleet_in_orbit = self
                    .fleets
                    .iter()
                    .any(|f| f.owner_id == empire_id && f.system_id == sys_id && f.locked_battle_id.is_none());
                if !has_fleet_in_orbit {
                    return Err(SimError::InvalidAction("Move a fleet into orbit above this planet first".into()));
                }
                let hostile_fleet_in_orbit = self
                    .fleets
                    .iter()
                    .any(|f| f.owner_id == def_owner && f.system_id == sys_id);
                if hostile_fleet_in_orbit {
                    return Err(SimError::InvalidAction("Clear enemy fleet from orbit first".into()));
                }

                let atk_emp = self.empires.iter().find(|e| e.id == empire_id).unwrap();
                let def_emp = self.empires.iter().find(|e| e.id == def_owner).unwrap();
                let chosen = loadout.unwrap_or(InvasionDoctrine::CombinedArms);
                let mut atk_units = match chosen {
                    InvasionDoctrine::CombinedArms => vec![
                        UnitClass::Infantry,
                        UnitClass::Armor,
                        UnitClass::SiegeArtillery,
                        UnitClass::Infantry,
                    ],
                    InvasionDoctrine::SiegeBreaker => vec![
                        UnitClass::SiegeArtillery,
                        UnitClass::SiegeArtillery,
                        UnitClass::Armor,
                        UnitClass::Armor,
                    ],
                    InvasionDoctrine::SurgicalStrike => vec![
                        UnitClass::Infantry,
                        UnitClass::Armor,
                        UnitClass::Specialist,
                        UnitClass::Infantry,
                    ],
                };
                if atk_emp.ascension_tier >= 1 {
                    atk_units.push(UnitClass::Specialist);
                }
                let siege_atk = if atk_emp.has_tech("siege_engineering") { 1 } else { 0 };
                let siege_hp = if atk_emp.has_tech("siege_engineering") { 2 } else { 0 };
                let atk_bp = FleetBlueprint {
                    empire_id,
                    units: atk_units,
                    tech_attack_bonus: atk_emp.tech_attack_bonus() + siege_atk,
                    tech_hp_bonus: atk_emp.tech_hp_bonus() + siege_hp,
                    ascension: atk_emp.ascension.tactical_power(),
                    doctrine: StandingDoctrine::Aggressive,
                    military: atk_emp.military_doctrine(),
                };
                let idiran_hp = if def_emp.doctrine == AntagonistDoctrine::IdiranCrusader { 2 } else { 0 };
                let def_bp = FleetBlueprint {
                    empire_id: def_owner,
                    units: vec![UnitClass::Infantry, UnitClass::Armor, UnitClass::Infantry],
                    tech_attack_bonus: def_emp.tech_attack_bonus(),
                    tech_hp_bonus: def_emp.tech_hp_bonus() + idiran_hp,
                    ascension: def_emp.ascension.tactical_power(),
                    doctrine: StandingDoctrine::Defensive,
                    military: def_emp.military_doctrine(),
                };

                let bid = self.next_battle_id;
                self.next_battle_id += 1;
                let mut battle = TacticalState::new(
                    bid,
                    sys_id,
                    Some(planet_id),
                    planet_name.clone(),
                    BattleMode::Ground,
                    self.tick ^ (planet_id as u64 * 97),
                    None,
                    &atk_bp,
                    &def_bp,
                );
                if sabotaged {
                    battle.sabotage_planetary_shields();
                    if let Some(p) = self.planets.iter_mut().find(|p| p.id == planet_id) {
                        p.shields_sabotaged = false;
                    }
                }
                self.active_battles.push(battle);
                self.push_digest("Combat", format!("Planetary Ground Invasion launched on {}!", planet_name));
                if self.pause_on_battle {
                    self.paused = true;
                }
            }
            GameCommand::RepairPlanet {
                empire_id,
                planet_id,
            } => {
                let cost = 30.0;
                {
                    let p = self
                        .planets
                        .iter()
                        .find(|p| p.id == planet_id)
                        .ok_or(SimError::PlanetNotFound(planet_id))?;
                    if p.owner_id != Some(empire_id) {
                        return Err(SimError::Unauthorized);
                    }
                    if p.devastation <= 0.1 {
                        return Err(SimError::InvalidAction("Planet has no devastation to repair".into()));
                    }
                }
                let emp = self
                    .empires
                    .iter_mut()
                    .find(|e| e.id == empire_id)
                    .ok_or(SimError::EmpireNotFound(empire_id))?;
                if emp.resources.minerals < cost {
                    return Err(SimError::InsufficientResources(format!("{} Minerals", cost)));
                }
                emp.resources.minerals -= cost;
                let mut pname = String::new();
                if let Some(p) = self.planets.iter_mut().find(|p| p.id == planet_id) {
                    p.devastation = (p.devastation - 25.0).max(0.0);
                    pname = p.name.clone();
                }
                self.push_digest("Economy", format!("Rebuilt urban infrastructure on {} (-25% Devastation).", pname));
                self.recalculate_incomes();
            }
            GameCommand::ResolveAnomaly {
                empire_id,
                anomaly_id,
                choice_id,
            } => {
                let mut clue_found = false;
                let mut msg = String::new();
                let emp = self
                    .empires
                    .iter_mut()
                    .find(|e| e.id == empire_id)
                    .ok_or(SimError::EmpireNotFound(empire_id))?;
                let sci_bonus = 1.0 + (emp.leader_level(LeaderRole::ChiefScientist) as f64) * 0.25;
                let anom = emp
                    .anomalies
                    .iter_mut()
                    .find(|a| a.id == anomaly_id && !a.resolved)
                    .ok_or_else(|| SimError::InvalidAction("Anomaly not found or already resolved".into()))?;
                let choice = anom
                    .choices
                    .iter()
                    .find(|c| c.id == choice_id)
                    .cloned()
                    .ok_or_else(|| SimError::InvalidAction("Invalid anomaly choice".into()))?;
                anom.resolved = true;
                let title = anom.title.clone();

                emp.resources.minerals += choice.minerals;
                emp.resources.energy += choice.energy;
                emp.resources.alloys += choice.alloys;
                emp.resources.unity += choice.unity;
                emp.resources.exotics += choice.exotics;
                if choice.research > 0.0 {
                    emp.add_bonus_research(choice.research * sci_bonus);
                }
                if choice.grants_precursor_clue {
                    clue_found = true;
                    if let Some(q) = emp.quests.iter_mut().find(|q| q.id == "precursor_chain") {
                        q.progress = (q.progress + 1).min(q.target);
                        if q.progress >= q.target {
                            q.completed = true;
                        }
                    }
                }
                if let Some(sci) = emp.leaders.iter_mut().find(|l| l.role == LeaderRole::ChiefScientist) {
                    sci.add_xp(30);
                }
                msg = format!(
                    "Resolved anomaly '{}' ({}): {}{}",
                    title,
                    choice.label,
                    choice.reward_summary,
                    if clue_found { " [Precursor Clue!]" } else { "" }
                );
                self.push_digest("Anomaly", msg);
            }
            GameCommand::ActivateEdict { empire_id, edict } => {
                let emp = self
                    .empires
                    .iter_mut()
                    .find(|e| e.id == empire_id)
                    .ok_or(SimError::EmpireNotFound(empire_id))?;
                if edict == EdictKind::PrecursorTriumph && !emp.precursor_relic_unlocked {
                    return Err(SimError::InvalidAction(
                        "Complete the Precursor Quest Chain to unlock this Relic Triumph".into(),
                    ));
                }
                let cost = edict.unity_cost();
                if emp.resources.unity < cost {
                    return Err(SimError::InsufficientResources(format!("{} Unity", cost)));
                }
                emp.resources.unity -= cost;
                if let Some(existing) = emp.active_boosts.iter_mut().find(|b| b.kind == edict) {
                    existing.ticks_remaining = edict.duration_ticks();
                } else {
                    emp.active_boosts.push(ActiveBoost {
                        kind: edict,
                        ticks_remaining: edict.duration_ticks(),
                    });
                }
                self.push_digest("Edict", format!("Activated Empire Boost: {}!", edict.title()));
                self.recalculate_incomes();
            }
            GameCommand::ClaimQuest {
                empire_id,
                quest_id,
            } => {
                let emp = self
                    .empires
                    .iter_mut()
                    .find(|e| e.id == empire_id)
                    .ok_or(SimError::EmpireNotFound(empire_id))?;
                let q = emp
                    .quests
                    .iter_mut()
                    .find(|q| q.id == quest_id)
                    .ok_or_else(|| SimError::InvalidAction("Quest not found".into()))?;
                if !q.completed || q.claimed {
                    return Err(SimError::InvalidAction("Quest not ready to claim".into()));
                }
                q.claimed = true;
                let title = q.title.clone();
                let mut unlock_precursor_vault = false;
                match quest_id.as_str() {
                    "frontier_expansion" => {
                        emp.resources.minerals += 60.0;
                        emp.resources.alloys += 40.0;
                        emp.resources.unity += 25.0;
                    }
                    "precursor_chain" => {
                        emp.resources.unity += 50.0;
                        emp.resources.exotics += 6.0;
                        emp.precursor_relic_unlocked = true;
                        emp.explored_systems.insert(36);
                        unlock_precursor_vault = true;
                    }
                    "first_contact_protocol" => {
                        emp.resources.unity += 40.0;
                        emp.add_bonus_research(35.0);
                    }
                    "ascension_trial" => {
                        emp.resources.unity += 50.0;
                        emp.resources.exotics += 5.0;
                    }
                    _ => {}
                }
                for leader in &mut emp.leaders {
                    leader.add_xp(25);
                }
                if unlock_precursor_vault {
                    if let Some(vault) = self.systems.iter_mut().find(|s| s.id == 36) {
                        vault.hidden_until_precursor = false;
                    }
                    for sid in [30u32, 35u32] {
                        if let Some(s) = self.systems.iter_mut().find(|s| s.id == sid) {
                            if !s.hyperlanes.contains(&36) {
                                s.hyperlanes.push(36);
                            }
                        }
                    }
                    self.push_digest(
                        "Precursors",
                        "EXTINCT PRECURSOR HOMEWORLD REVEALED! Hyperlanes to Meridian Vault (Aethelgard Relic World) are now open!",
                    );
                    if empire_id == 1 {
                        self.trigger_story_chapter(chapter_4_excession_and_subliming());
                    }
                }
                self.push_digest("Quest", format!("Quest Completed & Claimed: '{}'!", title));
                self.recalculate_incomes();
            }
            GameCommand::PetitionFallenEmpire {
                empire_id,
                target_empire_id,
            } => {
                let is_stagnant = self
                    .empires
                    .iter()
                    .find(|e| e.id == target_empire_id)
                    .map(|e| e.archetype == EmpireArchetype::StagnantAscendancy)
                    .unwrap_or(false);
                if !is_stagnant {
                    return Err(SimError::InvalidAction(
                        "Only a Dormant Stagnant Ascendancy answers petitions".into(),
                    ));
                }
                let emp = self
                    .empires
                    .iter_mut()
                    .find(|e| e.id == empire_id)
                    .ok_or(SimError::EmpireNotFound(empire_id))?;
                if emp.resources.unity < 60.0 {
                    return Err(SimError::InsufficientResources("60 Unity".into()));
                }
                emp.resources.unity -= 60.0;
                emp.resources.exotics += 3.0;
                emp.add_bonus_research(60.0);
                self.push_digest(
                    "Diplomacy",
                    "The Echelon Keepers indulged your petition: +60 Research & +3 Exotics bestowed.",
                );
            }
            GameCommand::CommissionMind {
                empire_id,
                planet_id,
            } => {
                {
                    let p = self
                        .planets
                        .iter()
                        .find(|p| p.id == planet_id)
                        .ok_or(SimError::PlanetNotFound(planet_id))?;
                    if p.owner_id != Some(empire_id) {
                        return Err(SimError::Unauthorized);
                    }
                    if p.mind_name.is_some() {
                        return Err(SimError::InvalidAction("This world already has a Named Hub Mind".into()));
                    }
                }
                let emp = self
                    .empires
                    .iter_mut()
                    .find(|e| e.id == empire_id)
                    .ok_or(SimError::EmpireNotFound(empire_id))?;
                if emp.resources.unity < 40.0 {
                    return Err(SimError::InsufficientResources("40 Unity".into()));
                }
                if emp.resources.exotics < 2.0 {
                    return Err(SimError::InsufficientResources("2 Exotics".into()));
                }
                emp.resources.unity -= 40.0;
                emp.resources.exotics -= 2.0;

                let mind_names = [
                    ("Gravity Was Optional", MindTrait::Eccentric),
                    ("Quietly Observing Your Borders", MindTrait::QuietlyBelligerent),
                    ("Mistake Not...", MindTrait::BenevolentHub),
                    ("Anticipation of a New Lover's Arrival", MindTrait::Eccentric),
                    ("Zero-G Etiquette", MindTrait::BenevolentHub),
                    ("Falling Outside the Normal Moral Constraints", MindTrait::QuietlyBelligerent),
                ];
                let (mname, mtrait) = mind_names[(planet_id as usize + self.tick as usize) % mind_names.len()];
                let mut pname = String::new();
                if let Some(p) = self.planets.iter_mut().find(|p| p.id == planet_id) {
                    p.mind_name = Some(mname.into());
                    p.mind_trait = Some(mtrait);
                    pname = p.name.clone();
                }
                self.push_digest(
                    "Minds",
                    format!("Commissioned Hub Mind '{}' ({:?}) on {}!", mname, mtrait, pname),
                );
                if empire_id == 1 {
                    self.trigger_story_chapter(chapter_3_minds_and_technocore());
                }
                self.recalculate_incomes();
            }
            GameCommand::ConstructOrbital {
                empire_id,
                system_id,
            } => {
                let sys_name = {
                    let s = self
                        .systems
                        .iter()
                        .find(|s| s.id == system_id)
                        .ok_or_else(|| SimError::InvalidAction("System not found".into()))?;
                    if s.owner_id != Some(empire_id) {
                        return Err(SimError::Unauthorized);
                    }
                    s.name.clone()
                };
                if self.planets.iter().any(|p| p.system_id == system_id && p.is_orbital) {
                    return Err(SimError::InvalidAction(
                        "Limit 1 Culture Orbital per star system".into(),
                    ));
                }
                let emp = self
                    .empires
                    .iter_mut()
                    .find(|e| e.id == empire_id)
                    .ok_or(SimError::EmpireNotFound(empire_id))?;
                if !emp.has_tech("orbital_relays") && emp.ascension != AscensionPath::Voidborn {
                    return Err(SimError::InvalidAction(
                        "Requires Orbital Supply Relays tech or Voidborn Ascension".into(),
                    ));
                }
                if emp.resources.alloys < 90.0 {
                    return Err(SimError::InsufficientResources("90 Alloys".into()));
                }
                if emp.resources.minerals < 60.0 {
                    return Err(SimError::InsufficientResources("60 Minerals".into()));
                }
                if emp.resources.exotics < 3.0 {
                    return Err(SimError::InsufficientResources("3 Exotics".into()));
                }
                emp.resources.alloys -= 90.0;
                emp.resources.minerals -= 60.0;
                emp.resources.exotics -= 3.0;

                let new_pid = self.planets.iter().map(|p| p.id).max().unwrap_or(10) + 1;
                let mut dists = HashMap::new();
                dists.insert(DistrictType::ResearchSpire, 1);
                dists.insert(DistrictType::Habitation, 1);
                dists.insert(DistrictType::Generator, 1);
                let orb_name = format!("{} Orbital", sys_name);
                self.planets.push(Planet {
                    id: new_pid,
                    system_id,
                    name: orb_name.clone(),
                    owner_id: Some(empire_id),
                    traits: vec![PlanetTrait::AncientRelics],
                    max_districts: 14,
                    districts: dists,
                    governor: GovernorPolicy::Balanced,
                    build_queue: vec![],
                    build_progress: 0,
                    ship_queue: vec![],
                    devastation: 0.0,
                    population: 6.0,
                    stability: 92.0,
                    supply_connected: true,
                    is_orbital: true,
                    mind_name: Some("Hub Mind — Orbital Ring".into()),
                    mind_trait: Some(MindTrait::BenevolentHub),
                    shields_sabotaged: false,
                });
                if let Some(s) = self.systems.iter_mut().find(|s| s.id == system_id) {
                    s.planet_ids.push(new_pid);
                }
                self.push_digest(
                    "Megastructure",
                    format!("Constructed Culture-class {} (immune to ground devastation)!", orb_name),
                );
                self.recalculate_incomes();
            }
            GameCommand::RunSpecialCircumstances {
                empire_id,
                target_empire_id,
                op,
            } => {
                let target_doctrine = self
                    .empires
                    .iter()
                    .find(|e| e.id == target_empire_id)
                    .ok_or(SimError::EmpireNotFound(target_empire_id))?
                    .doctrine;
                let target_name = self
                    .empires
                    .iter()
                    .find(|e| e.id == target_empire_id)
                    .unwrap()
                    .name
                    .clone();
                let emp = self
                    .empires
                    .iter_mut()
                    .find(|e| e.id == empire_id)
                    .ok_or(SimError::EmpireNotFound(empire_id))?;

                match op {
                    SpecialCircumstancesOp::SabotageShields => {
                        if emp.resources.unity < 40.0 {
                            return Err(SimError::InsufficientResources("40 Unity".into()));
                        }
                        if emp.resources.exotics < 2.0 {
                            return Err(SimError::InsufficientResources("2 Exotics".into()));
                        }
                        emp.resources.unity -= 40.0;
                        emp.resources.exotics -= 2.0;
                    }
                    SpecialCircumstancesOp::SophonDisruption => {
                        if emp.resources.unity < 35.0 {
                            return Err(SimError::InsufficientResources("35 Unity".into()));
                        }
                        emp.resources.unity -= 35.0;
                    }
                    SpecialCircumstancesOp::CulturalHegemony => {
                        if target_doctrine == AntagonistDoctrine::FallenKeeper
                            || target_doctrine == AntagonistDoctrine::IdiranCrusader
                        {
                            return Err(SimError::InvalidAction(
                                "Fanatical Crusaders and Ancient Ascendancies resist soft Cultural Hegemony".into(),
                            ));
                        }
                        if emp.resources.unity < 55.0 {
                            return Err(SimError::InsufficientResources("55 Unity".into()));
                        }
                        emp.resources.unity -= 55.0;
                    }
                }
                let op_id = self.next_anomaly_id;
                self.next_anomaly_id += 1;
                let op_ticks = if emp.has_tech("special_circumstances_network") { 3 } else { 6 };
                emp.pending_ops.push(PendingCovertOp {
                    id: op_id,
                    target_empire_id,
                    op,
                    ticks_remaining: op_ticks,
                });
                self.push_digest(
                    "Special Circumstances",
                    format!(
                        "SC Operation {:?} dispatched against {} (completes in 6 days).",
                        op, target_name
                    ),
                );
            }
            GameCommand::UpgradeStarbase {
                empire_id,
                system_id,
            } => {
                let (cur_lvl, sname) = {
                    let s = self
                        .systems
                        .iter()
                        .find(|s| s.id == system_id)
                        .ok_or_else(|| SimError::InvalidAction("System not found".into()))?;
                    if s.owner_id != Some(empire_id) {
                        return Err(SimError::Unauthorized);
                    }
                    (s.starbase, s.name.clone())
                };
                let (next_lvl, cost) = match cur_lvl {
                    StarbaseLevel::None | StarbaseLevel::Outpost => (StarbaseLevel::Starport, 50.0),
                    StarbaseLevel::Starport => (StarbaseLevel::CitadelBastion, 90.0),
                    StarbaseLevel::CitadelBastion => {
                        return Err(SimError::InvalidAction("Starbase already at max Citadel Bastion".into()));
                    }
                };
                let emp = self
                    .empires
                    .iter_mut()
                    .find(|e| e.id == empire_id)
                    .ok_or(SimError::EmpireNotFound(empire_id))?;
                if emp.resources.alloys < cost {
                    return Err(SimError::InsufficientResources(format!("{} Alloys", cost)));
                }
                emp.resources.alloys -= cost;
                if let Some(s) = self.systems.iter_mut().find(|s| s.id == system_id) {
                    s.starbase = next_lvl;
                }
                self.push_digest(
                    "Infrastructure",
                    format!("Upgraded Starbase in {} to {:?}!", sname, next_lvl),
                );
                self.recalculate_incomes();
            }
            GameCommand::SetVassalTribute {
                empire_id,
                target_empire_id,
                tribute_rate,
            } => {
                let clamped = tribute_rate.clamp(0.05, 0.45);
                let mut updated = false;
                if let Some(rel) = self.relations.iter_mut().find(|r| {
                    (r.empire_a == empire_id && r.empire_b == target_empire_id)
                        || (r.empire_a == target_empire_id && r.empire_b == empire_id)
                }) {
                    if let RelationState::Vassal {
                        overlord_id,
                        tribute_rate: tr,
                        ..
                    } = &mut rel.state
                    {
                        if *overlord_id == empire_id {
                            *tr = clamped;
                            updated = true;
                        }
                    }
                }
                if !updated {
                    return Err(SimError::InvalidAction("Target empire is not your Vassal".into()));
                }
                self.push_digest(
                    "Diplomacy",
                    format!("Adjusted Vassal tribute contract to {}%.", (clamped * 100.0) as u32),
                );
                self.recalculate_incomes();
            }
            GameCommand::SetFleetOrder {
                empire_id,
                fleet_id,
                order,
            } => {
                let f = self
                    .fleets
                    .iter_mut()
                    .find(|f| f.id == fleet_id)
                    .ok_or(SimError::FleetNotFound(fleet_id))?;
                if f.owner_id != empire_id {
                    return Err(SimError::Unauthorized);
                }
                f.order = order;
            }
            GameCommand::ResolveStoryChapter {
                empire_id,
                chapter_id,
                choice_id,
            } => {
                let tick = self.tick;
                let emp = self
                    .empires
                    .iter_mut()
                    .find(|e| e.id == empire_id)
                    .ok_or(SimError::EmpireNotFound(empire_id))?;
                let ch = emp
                    .story_chapters
                    .iter_mut()
                    .find(|c| c.id == chapter_id && !c.resolved)
                    .ok_or_else(|| SimError::InvalidAction("Chapter not found or already resolved".into()))?;
                let choice = ch
                    .choices
                    .iter()
                    .find(|c| c.id == choice_id)
                    .cloned()
                    .ok_or_else(|| SimError::InvalidAction("Invalid story choice".into()))?;
                ch.resolved = true;
                let act = ch.act;
                let title = ch.title.clone();

                emp.resources.energy += choice.energy;
                emp.resources.minerals += choice.minerals;
                emp.resources.alloys += choice.alloys;
                emp.resources.unity += choice.unity;
                emp.resources.exotics += choice.exotics;
                if choice.research > 0.0 {
                    emp.add_bonus_research(choice.research);
                }
                if let Some(flag) = choice.permanent_flag {
                    emp.story_flags.insert(flag);
                }
                emp.chronicle.push(ChronicleEntry {
                    tick,
                    act,
                    heading: title.clone(),
                    prose: choice.chronicle_prose.clone(),
                });
                self.push_digest("Chronicle", format!("{} — {}", title, choice.label));
                self.recalculate_incomes();
            }
        }
        Ok(())
    }

    fn trigger_story_chapter(&mut self, chapter: StoryChapter) {
        if let Some(emp) = self.empires.iter_mut().find(|e| e.id == 1) {
            if !emp.story_chapters.iter().any(|c| c.id == chapter.id) {
                emp.story_chapters.push(chapter);
            }
        }
    }

    fn awaken_fallen_empires(&mut self, reason: &str) {
        let mut awakened = false;
        for emp in &mut self.empires {
            if emp.archetype == EmpireArchetype::StagnantAscendancy {
                emp.archetype = EmpireArchetype::AwakenedEmpire;
                awakened = true;
            }
        }
        if awakened {
            self.push_digest(
                "Awakening",
                format!(
                    "THE ECHELON KEEPERS HAVE AWAKENED ({})! An ancient Dormant Ascendancy now mobilizes its Dreadnought Armada!",
                    reason
                ),
            );
        }
    }

    fn commit_battle_outcome(
        &mut self,
        battle_id: u32,
        system_id: u32,
        planet_id: Option<u32>,
        mode: BattleMode,
        outcome: BattleOutcome,
    ) {
        if mode == BattleMode::Space {
            // Update fleets participating in this orbital battle
            for f in &mut self.fleets {
                if f.locked_battle_id == Some(battle_id) {
                    f.locked_battle_id = None;
                    if f.owner_id == outcome.winner_empire_id {
                        f.units = match outcome.winner {
                            Team::Attacker => outcome.attacker_survivors.clone(),
                            Team::Defender => outcome.defender_survivors.clone(),
                        };
                    } else {
                        f.units = match outcome.winner {
                            Team::Attacker => outcome.defender_survivors.clone(),
                            Team::Defender => outcome.attacker_survivors.clone(),
                        };
                    }
                }
            }
            self.fleets.retain(|f| !f.units.is_empty());

            // Transfer system only if no enemy-owned planets remain (otherwise require Ground Invasion!)
            let has_enemy_planet = self
                .planets
                .iter()
                .any(|p| p.system_id == system_id && p.owner_id == Some(outcome.loser_empire_id));
            if !has_enemy_planet {
                if let Some(sys) = self.systems.iter_mut().find(|s| s.id == system_id) {
                    sys.owner_id = Some(outcome.winner_empire_id);
                }
            }
        } else if let Some(pid) = planet_id {
            // Ground combat: apply city/infrastructure devastation and transfer planet if attacker won
            let mut pname = String::new();
            if let Some(p) = self.planets.iter_mut().find(|p| p.id == pid) {
                p.owner_id = Some(outcome.winner_empire_id);
                p.devastation = (p.devastation + outcome.planet_devastation).min(100.0);
                pname = p.name.clone();
            }
            if outcome.planet_devastation > 0.0 {
                self.push_digest(
                    "Economy",
                    format!(
                        "{} suffered {}% city/infrastructure devastation — economic output reduced until repaired!",
                        pname, outcome.planet_devastation as u32
                    ),
                );
                if outcome.planet_devastation >= 40.0 {
                    self.push_digest(
                        "Galactic Convention",
                        format!(
                            "GALACTIC OUTRAGE: Heavy orbital bombardment of {}'s cities drew condemnation across the galaxy!",
                            pname
                        ),
                    );
                }
            }
            if let Some(sys) = self.systems.iter_mut().find(|s| s.id == system_id) {
                sys.owner_id = Some(outcome.winner_empire_id);
            }
        }

        // Add war exhaustion to loser
        for rel in &mut self.relations {
            if let RelationState::AtWar {
                exhaustion_a,
                exhaustion_b,
                ..
            } = &mut rel.state
            {
                if rel.empire_a == outcome.loser_empire_id {
                    *exhaustion_a = (*exhaustion_a + 25.0).min(100.0);
                } else if rel.empire_b == outcome.loser_empire_id {
                    *exhaustion_b = (*exhaustion_b + 25.0).min(100.0);
                }
            }
        }

        self.active_battles.retain(|b| b.id != battle_id);
        let winner_name = self
            .empires
            .iter()
            .find(|e| e.id == outcome.winner_empire_id)
            .map(|e| e.name.clone())
            .unwrap_or_else(|| format!("Empire {}", outcome.winner_empire_id));
        self.push_digest(
            "Combat",
            format!(
                "{} won tactical battle in system #{} ({}).",
                winner_name, system_id, outcome.reason
            ),
        );
        self.recalculate_incomes();
    }

    /// Advances the galaxy simulation by 1 deterministic tick.
    pub fn step_tick(&mut self) {
        if self.paused {
            return;
        }
        self.tick += 1;

        // 1. Multi-Turn Covert Ops completion
        let mut completed_ops: Vec<(u32, u32, SpecialCircumstancesOp)> = vec![];
        for emp in &mut self.empires {
            for op in &mut emp.pending_ops {
                if op.ticks_remaining > 0 {
                    op.ticks_remaining -= 1;
                }
            }
            let done: Vec<PendingCovertOp> = emp
                .pending_ops
                .iter()
                .filter(|o| o.ticks_remaining == 0)
                .cloned()
                .collect();
            emp.pending_ops.retain(|o| o.ticks_remaining > 0);
            for d in done {
                completed_ops.push((emp.id, d.target_empire_id, d.op));
            }
        }
        for (actor_id, target_id, op) in completed_ops {
            let target_name = self
                .empires
                .iter()
                .find(|e| e.id == target_id)
                .map(|e| e.name.clone())
                .unwrap_or_else(|| format!("Empire {}", target_id));
            // Covert op opinion blowback
            if let Some(rel) = self.relations.iter_mut().find(|r| {
                (r.empire_a == actor_id && r.empire_b == target_id)
                    || (r.empire_a == target_id && r.empire_b == actor_id)
            }) {
                rel.opinion = (rel.opinion - 15).max(-100);
            }
            match op {
                SpecialCircumstancesOp::SabotageShields => {
                    for p in &mut self.planets {
                        if p.owner_id == Some(target_id) {
                            p.shields_sabotaged = true;
                        }
                    }
                    self.push_digest(
                        "Special Circumstances",
                        format!("SC Sabotage complete: Planetary Shields offline across {}!", target_name),
                    );
                }
                SpecialCircumstancesOp::SophonDisruption => {
                    if let Some(t) = self.empires.iter_mut().find(|e| e.id == target_id) {
                        t.research_disrupted_ticks = 18;
                    }
                    self.push_digest(
                        "Special Circumstances",
                        format!("SC Sophon Disruption active on {} (-50% Research for 18 days)!", target_name),
                    );
                }
                SpecialCircumstancesOp::CulturalHegemony => {
                    if let Some(rel) = self.relations.iter_mut().find(|r| {
                        (r.empire_a == actor_id && r.empire_b == target_id)
                            || (r.empire_a == target_id && r.empire_b == actor_id)
                    }) {
                        rel.state = RelationState::Vassal {
                            overlord_id: actor_id,
                            vassal_id: target_id,
                            tribute_rate: 0.15,
                            loyalty: 80.0,
                        };
                    }
                    self.push_digest(
                        "Special Circumstances",
                        format!("SC Cultural Hegemony complete: {} became a Protectorate Vassal!", target_name),
                    );
                }
            }
        }

        // 1b. Update Supply-Line Connectivity (Blockade check via BFS from each empire's capital)
        self.update_supply_lines();

        // 1c. Economy & Resource Production
        self.recalculate_incomes();
        for emp in &mut self.empires {
            // Tick down timed Empire Edicts / Boosts & Sophon research disruption
            for b in &mut emp.active_boosts {
                if b.ticks_remaining > 0 {
                    b.ticks_remaining -= 1;
                }
            }
            emp.active_boosts.retain(|b| b.ticks_remaining > 0);
            if emp.research_disrupted_ticks > 0 {
                emp.research_disrupted_ticks -= 1;
            }
            if emp.doctrine_refit_ticks > 0 {
                emp.doctrine_refit_ticks -= 1;
            }

            emp.resources.energy = (emp.resources.energy + emp.net_income.energy).max(0.0);
            emp.resources.minerals = (emp.resources.minerals + emp.net_income.minerals).max(0.0);
            emp.resources.organics = (emp.resources.organics + emp.net_income.organics).max(0.0);
            emp.resources.alloys = (emp.resources.alloys + emp.net_income.alloys).max(0.0);
            emp.resources.unity = (emp.resources.unity + emp.net_income.unity).max(0.0);
            emp.resources.exotics = (emp.resources.exotics + emp.net_income.exotics).max(0.0);

            // 3 Parallel Tech Tracks (Astrophysics, Industry, Society) scaled by Empire Size Sprawl!
            let res_mult = if emp.research_disrupted_ticks > 0 && !emp.has_tech("effector_warfare") {
                0.5
            } else {
                1.0
            };
            let total_res = (emp.net_income.research * res_mult).max(1.5);
            let active_slots = [
                emp.active_astro.is_some(),
                emp.active_ind.is_some(),
                emp.active_soc.is_some(),
            ]
            .into_iter()
            .filter(|&b| b)
            .count();
            if active_slots > 0 {
                let per_slot = total_res / active_slots as f64;
                let sprawl_mult = emp.sprawl_cost_multiplier();

                if let Some(tid) = emp.active_astro.clone() {
                    if let Some(def) = find_tech(&tid) {
                        emp.progress_astro += per_slot;
                        if emp.progress_astro >= def.cost * sprawl_mult {
                            emp.unlocked_techs.insert(tid);
                            emp.active_astro = None;
                            emp.progress_astro = 0.0;
                        }
                    }
                }
                if let Some(tid) = emp.active_ind.clone() {
                    if let Some(def) = find_tech(&tid) {
                        emp.progress_ind += per_slot;
                        if emp.progress_ind >= def.cost * sprawl_mult {
                            emp.unlocked_techs.insert(tid);
                            emp.active_ind = None;
                            emp.progress_ind = 0.0;
                        }
                    }
                }
                if let Some(tid) = emp.active_soc.clone() {
                    if let Some(def) = find_tech(&tid) {
                        emp.progress_soc += per_slot;
                        if emp.progress_soc >= def.cost * sprawl_mult {
                            emp.unlocked_techs.insert(tid);
                            emp.active_soc = None;
                            emp.progress_soc = 0.0;
                        }
                    }
                }
            }
        }

        // 2. Planet Construction & Autonomous Governors
        let mut governor_builds: Vec<(u32, u32, DistrictType)> = vec![];
        let repair_boost_emps: HashSet<u32> = self
            .empires
            .iter()
            .filter(|e| e.has_boost(EdictKind::EmergencyReconstruction))
            .map(|e| e.id)
            .collect();

        for p in &mut self.planets {
            let Some(owner_id) = p.owner_id else { continue };
            // Population growth & Planetary Stability dynamics
            let has_organics = self
                .empires
                .iter()
                .find(|e| e.id == owner_id)
                .map(|e| e.resources.organics > 1.0)
                .unwrap_or(true);
            if has_organics && p.population < (p.max_districts as f64 * 1.8) {
                p.population = (p.population + 0.14).min(p.max_districts as f64 * 1.8);
            }
            let target_stab = (85.0
                - p.devastation * 0.5
                - if !p.supply_connected { 15.0 } else { 0.0 }
                + if p.mind_name.is_some() { 10.0 } else { 0.0 }
                + (p.district_count(DistrictType::Habitation) as f64 * 4.0))
                .clamp(20.0, 100.0);
            p.stability += (target_stab - p.stability) * 0.15;

            // Gradual reconstruction of city/infrastructure devastation
            if p.devastation > 0.0 {
                let mut repair = if p.governor == GovernorPolicy::Manual { 1.0 } else { 2.0 };
                if repair_boost_emps.contains(&owner_id) {
                    repair *= 2.0;
                }
                p.devastation = (p.devastation - repair).max(0.0);
            }
            let speed_bonus = self
                .empires
                .iter()
                .find(|e| e.id == owner_id)
                .map(|e| if e.has_tech("colonial_governors") { 2 } else { 1 })
                .unwrap_or(1);

            if let Some(&next_dist) = p.build_queue.first() {
                p.build_progress += speed_bonus;
                if p.build_progress >= next_dist.build_ticks() {
                    p.build_queue.remove(0);
                    p.build_progress = 0;
                    *p.districts.entry(next_dist).or_insert(0) += 1;
                }
            } else if p.governor != GovernorPolicy::Manual
                && p.total_districts() < p.max_districts
            {
                let choice = choose_governor_district(p);
                governor_builds.push((owner_id, p.id, choice));
            }
        }

        for (emp_id, pid, dist) in governor_builds {
            let cost = dist.mineral_cost();
            if let Some(emp) = self.empires.iter_mut().find(|e| e.id == emp_id) {
                if emp.resources.minerals >= cost + 20.0 {
                    emp.resources.minerals -= cost;
                    if let Some(p) = self.planets.iter_mut().find(|p| p.id == pid) {
                        p.build_queue.push(dist);
                    }
                }
            }
        }

        // 2b. Advance Planetary Shipyard Build Queues
        let mut completed_ships: Vec<(u32, u32, UnitClass, String)> = vec![];
        for p in &mut self.planets {
            let Some(owner_id) = p.owner_id else { continue };
            if let Some(front) = p.ship_queue.first_mut() {
                if front.ticks_remaining > 0 {
                    front.ticks_remaining -= 1;
                }
                if front.ticks_remaining == 0 {
                    let cls = front.class;
                    let pname = p.name.clone();
                    let sid = p.system_id;
                    p.ship_queue.remove(0);
                    completed_ships.push((owner_id, sid, cls, pname));
                }
            }
        }
        for (owner_id, system_id, class, pname) in completed_ships {
            if let Some(fleet) = self.fleets.iter_mut().find(|f| {
                f.owner_id == owner_id
                    && f.system_id == system_id
                    && f.locked_battle_id.is_none()
                    && f.units.len() < 5
            }) {
                fleet.units.push(class);
            } else {
                let fid = self.next_fleet_id;
                self.next_fleet_id += 1;
                self.fleets.push(Fleet {
                    id: fid,
                    name: format!("Task Force {}", fid),
                    owner_id,
                    system_id,
                    path: vec![],
                    travel_progress: 0.0,
                    units: vec![class],
                    doctrine: StandingDoctrine::Aggressive,
                    order: FleetOrder::Idle,
                    locked_battle_id: None,
                });
            }
            if owner_id == 1 {
                self.push_digest("Shipyard", format!("{:?} launched from {}!", class, pname));
            }
        }

        // 3. Fleet Movement
        let fleet_speeds: HashMap<u32, f64> = self
            .empires
            .iter()
            .map(|e| {
                let mut spd = if e.has_tech("hyperlane_mapping") { 0.45 } else { 0.34 };
                if e.has_boost(EdictKind::SurveyThrusters) {
                    spd *= 1.45;
                }
                (e.id, spd)
            })
            .collect();

        for f in &mut self.fleets {
            if f.locked_battle_id.is_some() || f.path.is_empty() {
                continue;
            }
            let spd = fleet_speeds.get(&f.owner_id).copied().unwrap_or(0.34);
            f.travel_progress += spd;
            if f.travel_progress >= 1.0 {
                f.travel_progress = 0.0;
                f.system_id = f.path.remove(0);
            }
        }

        // Exploration, Surveying & First Contact when fleets enter star systems!
        let mut survey_events: Vec<(u32, u32, String)> = vec![];
        let mut first_contacts: Vec<(u32, u32)> = vec![];

        for f in &self.fleets {
            let sys_id = f.system_id;
            let owner = f.owner_id;
            let (sys_name, sys_owner, neighbors) = {
                let Some(sys) = self.systems.iter().find(|s| s.id == sys_id) else {
                    continue;
                };
                (sys.name.clone(), sys.owner_id, sys.hyperlanes.clone())
            };

            if let Some(emp) = self.empires.iter_mut().find(|e| e.id == owner) {
                emp.explored_systems.insert(sys_id);
                if emp.surveyed_systems.insert(sys_id) {
                    // Survey discovery bonus!
                    emp.resources.unity += 10.0;
                    emp.add_bonus_research(12.0);
                    survey_events.push((owner, sys_id, sys_name));
                }
            }

            // First Contact if this system or an adjacent system belongs to another empire
            if let Some(other) = sys_owner {
                if other != owner {
                    first_contacts.push((owner, other));
                }
            }
            for nbr in neighbors {
                if let Some(nsys) = self.systems.iter().find(|s| s.id == nbr) {
                    if let Some(other) = nsys.owner_id {
                        if other != owner {
                            first_contacts.push((owner, other));
                        }
                    }
                }
            }

            // Claim unowned star systems entered by fleets (planets require explicit Colonization)
            if let Some(sys) = self.systems.iter_mut().find(|s| s.id == sys_id) {
                if sys.owner_id.is_none() {
                    sys.owner_id = Some(owner);
                }
            }
        }

        for (emp_id, sid, sname) in survey_events {
            if emp_id == 1 {
                self.push_digest(
                    "Exploration",
                    format!("Surveyed {}! (+10 Unity, +12 Research). Orbital Anomaly detected!", sname),
                );
                if let Some(layout) = self.systems.iter().find(|s| s.id == sid).map(|s| s.layout.clone()) {
                    let aid = self.next_anomaly_id;
                    self.next_anomaly_id += 1;
                    let anom = generate_anomaly_for_system(aid, sid, &sname, &layout);
                    if let Some(emp) = self.empires.iter_mut().find(|e| e.id == 1) {
                        emp.anomalies.push(anom);
                        if let Some(sci) = emp.leaders.iter_mut().find(|l| l.role == LeaderRole::ChiefScientist) {
                            sci.add_xp(20);
                        }
                    }
                }
            }
        }

        // Keep Player Quest progress in sync with empire milestones
        let owned_p_count = self.planets.iter().filter(|p| p.owner_id == Some(1)).count() as u32;
        if let Some(emp) = self.empires.iter_mut().find(|e| e.id == 1) {
            let surveyed_frontier = emp.surveyed_systems.len().saturating_sub(1) as u32;
            let contacts = emp.discovered_empires.len() as u32;
            let ascended = if emp.ascension_tier >= 1 { 1 } else { 0 };
            for q in &mut emp.quests {
                match q.id.as_str() {
                    "frontier_expansion" => {
                        let p_prog = (if surveyed_frontier >= 2 { 1 } else { 0 })
                            + (if owned_p_count >= 2 { 1 } else { 0 });
                        q.progress = p_prog.min(q.target);
                        if q.progress >= q.target {
                            q.completed = true;
                        }
                    }
                    "first_contact_protocol" => {
                        q.progress = contacts.min(q.target);
                        if q.progress >= q.target {
                            q.completed = true;
                        }
                    }
                    "ascension_trial" => {
                        q.progress = ascended;
                        if q.progress >= q.target {
                            q.completed = true;
                        }
                    }
                    _ => {}
                }
            }
        }

        for (a, b) in first_contacts {
            let mut newly_discovered = false;
            if let Some(emp) = self.empires.iter_mut().find(|e| e.id == a) {
                if emp.discovered_empires.insert(b) {
                    newly_discovered = true;
                }
            }
            if let Some(emp) = self.empires.iter_mut().find(|e| e.id == b) {
                emp.discovered_empires.insert(a);
            }
            if newly_discovered && a == 1 {
                let (other_name, other_portrait) = self
                    .empires
                    .iter()
                    .find(|e| e.id == b)
                    .map(|e| (e.name.clone(), e.portrait.clone()))
                    .unwrap_or_else(|| (format!("Empire {}", b), "/portraits/vaelor_warlord.jpg".into()));
                self.push_digest(
                    "First Contact",
                    format!("FIRST CONTACT established with the {}! Diplomacy is now open.", other_name),
                );
                self.trigger_story_chapter(chapter_2_dark_forest(&other_name, &other_portrait));
            }
        }

        // 4. Detect Hostile Fleet Encounters -> Spawn Tactical Battle
        let mut clashes: Vec<(u32, u32, u32)> = vec![]; // (system_id, fleet_a, fleet_b)
        for i in 0..self.fleets.len() {
            for j in (i + 1)..self.fleets.len() {
                let fa = &self.fleets[i];
                let fb = &self.fleets[j];
                if fa.system_id == fb.system_id
                    && fa.locked_battle_id.is_none()
                    && fb.locked_battle_id.is_none()
                    && self.are_at_war(fa.owner_id, fb.owner_id)
                {
                    clashes.push((fa.system_id, fa.id, fb.id));
                }
            }
        }

        for (sys_id, fa_id, fb_id) in clashes {
            let still_free = self
                .fleets
                .iter()
                .filter(|f| f.id == fa_id || f.id == fb_id)
                .all(|f| f.locked_battle_id.is_none());
            if !still_free {
                continue;
            }
            self.spawn_tactical_battle(sys_id, fa_id, fb_id);
        }

        // 5. Passive War Exhaustion & Vassal Loyalty / Rebellion
        let mut rebellions: Vec<(u32, u32)> = vec![];
        for rel in &mut self.relations {
            match &mut rel.state {
                RelationState::AtWar {
                    exhaustion_a,
                    exhaustion_b,
                    ..
                } => {
                    *exhaustion_a = (*exhaustion_a + 0.4).min(100.0);
                    *exhaustion_b = (*exhaustion_b + 0.4).min(100.0);
                }
                RelationState::Vassal {
                    overlord_id,
                    vassal_id,
                    tribute_rate,
                    loyalty,
                } => {
                    if *tribute_rate > 0.25 {
                        *loyalty = (*loyalty - 1.5).max(0.0);
                    } else if *tribute_rate <= 0.15 {
                        *loyalty = (*loyalty + 0.6).min(100.0);
                    }
                    if *loyalty <= 0.1 {
                        rebellions.push((*vassal_id, *overlord_id));
                    }
                }
                _ => {}
            }
        }
        for (vassal_id, overlord_id) in rebellions {
            if let Some(rel) = self.relations.iter_mut().find(|r| {
                (r.empire_a == vassal_id && r.empire_b == overlord_id)
                    || (r.empire_a == overlord_id && r.empire_b == vassal_id)
            }) {
                rel.state = RelationState::AtWar {
                    initiator_id: vassal_id,
                    goal: WarGoal::Humiliate,
                    exhaustion_a: 0.0,
                    exhaustion_b: 0.0,
                };
            }
            self.push_digest(
                "Rebellion",
                format!("VASSAL REBELLION! Empire #{} declared an Independence War!", vassal_id),
            );
        }

        // 6. Living Competitive AI Empire Decisions every 3 ticks
        if self.tick % 3 == 0 {
            self.run_ai_empires();
        }
    }

    fn spawn_tactical_battle(&mut self, system_id: u32, fa_id: u32, fb_id: u32) {
        let (fa, fb) = {
            let a = self.fleets.iter().find(|f| f.id == fa_id).cloned().unwrap();
            let b = self.fleets.iter().find(|f| f.id == fb_id).cloned().unwrap();
            // Ensure human player is Attacker (moves first) when involved
            let a_is_human = self
                .empires
                .iter()
                .find(|e| e.id == a.owner_id)
                .map(|e| !e.is_ai)
                .unwrap_or(false);
            if a_is_human {
                (a, b)
            } else {
                (b, a)
            }
        };

        let mut bp_a = self.fleet_blueprint(&fa);
        let mut bp_b = self.fleet_blueprint(&fb);

        // Chokepoint Citadel Bastion adds a defensive Cruiser garrison platform to the system owner!
        if let Some(sys) = self.systems.iter().find(|s| s.id == system_id) {
            if sys.starbase == StarbaseLevel::CitadelBastion {
                if sys.owner_id == Some(bp_a.empire_id) && bp_a.units.len() < 5 {
                    bp_a.units.push(UnitClass::Cruiser);
                } else if sys.owner_id == Some(bp_b.empire_id) && bp_b.units.len() < 5 {
                    bp_b.units.push(UnitClass::Cruiser);
                }
            }
        }
        let (sys_name, sys_layout) = self
            .systems
            .iter()
            .find(|s| s.id == system_id)
            .map(|s| (s.name.clone(), Some(s.layout.clone())))
            .unwrap_or_else(|| (format!("System {}", system_id), None));

        let bid = self.next_battle_id;
        self.next_battle_id += 1;
        let battle = TacticalState::new(
            bid,
            system_id,
            None,
            sys_name.clone(),
            BattleMode::Space,
            self.tick ^ (system_id as u64 * 31),
            sys_layout,
            &bp_a,
            &bp_b,
        );

        for f in &mut self.fleets {
            if f.id == fa.id || f.id == fb.id {
                f.locked_battle_id = Some(bid);
                f.path.clear();
            }
        }

        self.active_battles.push(battle);
        self.push_digest(
            "Combat",
            format!("Tactical Space Battle triggered in {}!", sys_name),
        );

        let involves_human = self
            .empires
            .iter()
            .any(|e| !e.is_ai && (e.id == fa.owner_id || e.id == fb.owner_id));
        if involves_human && self.pause_on_battle {
            self.paused = true;
        }
    }

    fn fleet_blueprint(&self, fleet: &Fleet) -> FleetBlueprint {
        let emp = self.empires.iter().find(|e| e.id == fleet.owner_id).unwrap();
        FleetBlueprint {
            empire_id: emp.id,
            units: fleet.units.clone(),
            tech_attack_bonus: emp.tech_attack_bonus(),
            tech_hp_bonus: emp.tech_hp_bonus(),
            ascension: emp.ascension.tactical_power(),
            doctrine: fleet.doctrine,
            military: emp.military_doctrine(),
        }
    }

    fn update_supply_lines(&mut self) {
        for emp_id in self.empires.iter().map(|e| e.id).collect::<Vec<_>>() {
            let Some(capital_sys) = self
                .planets
                .iter()
                .find(|p| p.owner_id == Some(emp_id))
                .map(|p| p.system_id)
            else {
                continue;
            };
            // Systems occupied by a hostile fleet block supply chains!
            let blockaded: HashSet<u32> = self
                .fleets
                .iter()
                .filter(|f| self.are_at_war(emp_id, f.owner_id))
                .map(|f| f.system_id)
                .collect();

            let mut reachable = HashSet::new();
            let mut q = VecDeque::new();
            if !blockaded.contains(&capital_sys) {
                reachable.insert(capital_sys);
                q.push_back(capital_sys);
            }
            while let Some(cur) = q.pop_front() {
                if let Some(sys) = self.systems.iter().find(|s| s.id == cur) {
                    for &nbr in &sys.hyperlanes {
                        if blockaded.contains(&nbr) || reachable.contains(&nbr) {
                            continue;
                        }
                        let friendly = self
                            .systems
                            .iter()
                            .find(|s| s.id == nbr)
                            .map(|s| s.owner_id == Some(emp_id) || s.owner_id.is_none())
                            .unwrap_or(false);
                        if friendly {
                            reachable.insert(nbr);
                            q.push_back(nbr);
                        }
                    }
                }
            }
            for p in &mut self.planets {
                if p.owner_id == Some(emp_id) {
                    p.supply_connected = reachable.contains(&p.system_id);
                }
            }
        }
    }

    fn run_ai_empires(&mut self) {
        let ai_ids: Vec<u32> = self
            .empires
            .iter()
            .filter(|e| e.is_ai && e.archetype != EmpireArchetype::StagnantAscendancy)
            .map(|e| e.id)
            .collect();

        for ai_id in ai_ids {
            let doctrine = self
                .empires
                .iter()
                .find(|e| e.id == ai_id)
                .map(|e| e.doctrine)
                .unwrap_or(AntagonistDoctrine::Balanced);

            // 1. Pick next tech in each of the 3 parallel domains if idle
            let (need_a, need_i, need_s, unlocked) = {
                let e = self.empires.iter().find(|e| e.id == ai_id).unwrap();
                (
                    e.active_astro.is_none(),
                    e.active_ind.is_none(),
                    e.active_soc.is_none(),
                    e.unlocked_techs.clone(),
                )
            };
            for (need, dom) in [
                (need_a, TechDomain::Astrophysics),
                (need_i, TechDomain::Industry),
                (need_s, TechDomain::Society),
            ] {
                if need {
                    if let Some(next_t) = tech_catalog().into_iter().find(|t| {
                        t.domain == dom
                            && !unlocked.contains(t.id)
                            && t.prereqs.iter().all(|p| unlocked.contains(*p))
                    }) {
                        let _ = self.apply_command(GameCommand::SelectTech {
                            empire_id: ai_id,
                            tech_id: next_t.id.to_string(),
                        });
                    }
                }
            }

            // 2. Colonize habitable worlds inside owned systems
            let col_pid = self
                .planets
                .iter()
                .find(|p| {
                    p.owner_id.is_none()
                        && self
                            .systems
                            .iter()
                            .any(|s| s.id == p.system_id && s.owner_id == Some(ai_id) && !s.hidden_until_precursor)
                })
                .map(|p| p.id);
            if let Some(pid) = col_pid {
                let _ = self.apply_command(GameCommand::ColonizePlanet {
                    empire_id: ai_id,
                    planet_id: pid,
                });
            }

            // 3. Build warships up to 5 units per fleet
            let alloys = self
                .empires
                .iter()
                .find(|e| e.id == ai_id)
                .map(|e| e.resources.alloys)
                .unwrap_or(0.0);
            let fleet_size: usize = self
                .fleets
                .iter()
                .filter(|f| f.owner_id == ai_id)
                .map(|f| f.units.len())
                .sum();
            if alloys >= 50.0 && fleet_size < 5 {
                if let Some(pid) = self.planets.iter().find(|p| p.owner_id == Some(ai_id)).map(|p| p.id) {
                    let cls = if alloys >= 60.0 && fleet_size >= 3 {
                        UnitClass::Cruiser
                    } else {
                        UnitClass::Corvette
                    };
                    let _ = self.apply_command(GameCommand::BuildShip {
                        empire_id: ai_id,
                        planet_id: pid,
                        class: cls,
                    });
                }
            }

            // 4. Aggressive Doctrines (Idiran & Affront) declare war on bordering rivals once strong!
            if self.tick >= 36
                && fleet_size >= 4
                && matches!(
                    doctrine,
                    AntagonistDoctrine::IdiranCrusader | AntagonistDoctrine::AffrontBully
                )
            {
                let already_at_war = self
                    .empires
                    .iter()
                    .any(|e| e.id != ai_id && self.are_at_war(ai_id, e.id));
                if !already_at_war {
                    // Find a bordering Standard rival
                    let neighbor_enemy = self
                        .systems
                        .iter()
                        .filter(|s| s.owner_id == Some(ai_id))
                        .flat_map(|s| s.hyperlanes.iter())
                        .filter_map(|&nbr| {
                            self.systems
                                .iter()
                                .find(|ns| ns.id == nbr)
                                .and_then(|ns| ns.owner_id)
                        })
                        .find(|&other| {
                            other != ai_id
                                && self
                                    .empires
                                    .iter()
                                    .find(|e| e.id == other)
                                    .map(|e| e.archetype == EmpireArchetype::Standard)
                                    .unwrap_or(false)
                        });
                    if let Some(target_emp) = neighbor_enemy {
                        let _ = self.apply_command(GameCommand::DeclareWar {
                            empire_id: ai_id,
                            target_empire_id: target_emp,
                            goal: WarGoal::ClaimSystems,
                        });
                    }
                }
            }

            // 5. If an AI fleet holds uncontested orbit over an enemy planet, launch a Ground Invasion!
            let invade_pid = self
                .planets
                .iter()
                .find(|p| {
                    !p.is_orbital
                        && p.owner_id
                            .map(|o| o != ai_id && self.are_at_war(ai_id, o))
                            .unwrap_or(false)
                        && self.fleets.iter().any(|f| {
                            f.owner_id == ai_id
                                && f.system_id == p.system_id
                                && f.locked_battle_id.is_none()
                        })
                        && !self.fleets.iter().any(|f| {
                            f.owner_id != ai_id
                                && f.system_id == p.system_id
                                && self.are_at_war(ai_id, f.owner_id)
                        })
                })
                .map(|p| p.id);
            if let Some(pid) = invade_pid {
                let _ = self.apply_command(GameCommand::InvadePlanet {
                    empire_id: ai_id,
                    planet_id: pid,
                    loadout: Some(InvasionDoctrine::CombinedArms),
                });
            }

            // 6. Move idle AI fleets: attack enemies if at war, otherwise expand into adjacent unclaimed stars!
            let idle_fleet = self
                .fleets
                .iter()
                .find(|f| f.owner_id == ai_id && f.path.is_empty() && f.locked_battle_id.is_none())
                .map(|f| (f.id, f.system_id));
            if let Some((fid, cur_sys)) = idle_fleet {
                // If at war, march toward an enemy-owned system
                let war_target = self
                    .systems
                    .iter()
                    .find(|s| {
                        !s.hidden_until_precursor
                            && s.owner_id.map(|o| self.are_at_war(ai_id, o)).unwrap_or(false)
                    })
                    .map(|s| s.id);
                if let Some(tsys) = war_target {
                    let _ = self.apply_command(GameCommand::MoveFleet {
                        empire_id: ai_id,
                        fleet_id: fid,
                        target_system_id: tsys,
                    });
                } else {
                    // Expand into an adjacent unclaimed star
                    let frontier = self
                        .systems
                        .iter()
                        .find(|s| s.id == cur_sys)
                        .and_then(|s| {
                            s.hyperlanes.iter().copied().find(|&nbr| {
                                self.systems
                                    .iter()
                                    .find(|ns| ns.id == nbr)
                                    .map(|ns| ns.owner_id.is_none() && !ns.hidden_until_precursor)
                                    .unwrap_or(false)
                            })
                        });
                    if let Some(fsys) = frontier {
                        let _ = self.apply_command(GameCommand::MoveFleet {
                            empire_id: ai_id,
                            fleet_id: fid,
                            target_system_id: fsys,
                        });
                    }
                }
            }
        }
    }

    pub fn recalculate_incomes(&mut self) {
        let mut incomes: HashMap<u32, Resources> = HashMap::new();

        for emp in &self.empires {
            let mut inc = Resources {
                energy: 4.0,
                minerals: 4.0,
                organics: 2.0,
                alloys: 2.0,
                research: 4.0,
                unity: 2.5,
                exotics: 0.0,
            };

            let owned_planets: Vec<&Planet> = self
                .planets
                .iter()
                .filter(|p| p.owner_id == Some(emp.id))
                .collect();

            let has_mining_world = owned_planets
                .iter()
                .any(|p| p.district_count(DistrictType::Mining) >= 2);
            let has_forge_world = owned_planets
                .iter()
                .any(|p| p.district_count(DistrictType::Foundry) >= 2);
            let supply_synergy = (has_mining_world && has_forge_world) || emp.has_tech("orbital_relays");

            for p in owned_planets {
                let gen = p.district_count(DistrictType::Generator) as f64;
                let min = p.district_count(DistrictType::Mining) as f64;
                let agr = p.district_count(DistrictType::Agriculture) as f64;
                let fnd = p.district_count(DistrictType::Foundry) as f64;
                let res = p.district_count(DistrictType::ResearchSpire) as f64;

                let e_out = gen * 4.0;
                let mut m_out = min * 4.0;
                let mut o_out = agr * 3.5;
                let mut a_out = fnd * 2.5;
                let mut r_out = res * 4.0;

                if p.traits.contains(&PlanetTrait::TectonicRich) {
                    m_out *= 1.25;
                }
                if p.traits.contains(&PlanetTrait::AncientRelics) {
                    r_out *= 1.25;
                }
                if p.traits.contains(&PlanetTrait::HighGForge) {
                    a_out *= 1.20;
                }
                if p.traits.contains(&PlanetTrait::LushBiosphere) {
                    o_out *= 1.25;
                }
                if p.traits.contains(&PlanetTrait::ExoticVeins) {
                    inc.exotics += 0.5;
                }

                // Zones of Thought (Vernor Vinge): Slow Core boosts Minerals; Outer Beyond boosts Research
                let zone = self
                    .systems
                    .iter()
                    .find(|s| s.id == p.system_id)
                    .map(|s| s.zone)
                    .unwrap_or(ZoneOfThought::MiddleBeyond);
                if zone == ZoneOfThought::SlowCore {
                    m_out *= 1.15;
                } else if zone == ZoneOfThought::OuterBeyond {
                    r_out *= 1.20;
                }

                // Named Hub Mind planetary bonuses
                let (a_mind, r_mind, u_mind) = match p.mind_trait {
                    Some(MindTrait::Eccentric) => (1.0, 1.20, 1.0),
                    Some(MindTrait::QuietlyBelligerent) => (1.20, 1.0, 1.0),
                    Some(MindTrait::BenevolentHub) => (1.0, 1.0, 1.15),
                    None => (1.0, 1.0, 1.0),
                };

                // Systemic Economy: Devastation, Pop Efficiency, Stability, and Supply-Line Blockade!
                let dev_mult = 1.0 - (p.devastation / 100.0) * 0.75;
                let pop_mult = (0.55 + (p.population / 20.0) * 0.70).clamp(0.55, 1.35);
                let stab_mult = 0.50 + 0.50 * (p.stability / 100.0);
                let supply_mult = if p.supply_connected { 1.0 } else { 0.65 };
                let sys_mult = dev_mult * pop_mult * stab_mult * supply_mult;

                let e_out = e_out * sys_mult;
                let m_out = m_out * sys_mult;
                let o_out = o_out * sys_mult;
                let a_out = a_out * sys_mult * a_mind;
                let r_out = r_out * sys_mult * r_mind;

                // Upkeep
                let foundry_mineral_upkeep = fnd * if supply_synergy { 1.6 } else { 2.0 };
                let research_energy_upkeep = res * 1.5;

                inc.energy += e_out - research_energy_upkeep;
                inc.minerals += m_out - foundry_mineral_upkeep;
                inc.organics += o_out;
                inc.alloys += a_out;
                inc.research += r_out;
                inc.unity += (1.0 + (p.district_count(DistrictType::Habitation) as f64) * 0.8) * sys_mult * u_mind;
            }

            // Tech & 3-Tier Ascension modifiers
            if emp.has_tech("automated_foundries") {
                inc.alloys *= 1.25;
            }
            if emp.has_tech("deep_core_mining") {
                inc.minerals *= 1.25;
            }
            if emp.has_tech("hydroponic_domes") {
                inc.organics *= 1.25;
            }
            if emp.has_tech("orbital_telemetry") {
                inc.research *= 1.15;
            }
            if emp.has_tech("orbital_relays") {
                inc.alloys *= 1.15;
            }
            if emp.has_tech("zero_point_reactors") {
                inc.energy *= 1.25;
            }
            if emp.has_tech("fusion_thrusters") {
                inc.energy *= 1.10;
            }
            if emp.has_tech("mega_forges") {
                inc.alloys *= 1.30;
                inc.minerals *= 1.15;
            }
            if emp.has_tech("ringworld_scaffolding") {
                inc.energy *= 1.35;
                inc.minerals *= 1.35;
                inc.alloys *= 1.35;
            }
            if emp.has_tech("dark_matter_drives") {
                inc.energy *= 1.30;
                inc.research *= 1.25;
            }
            if emp.has_tech("exotic_harvesting") {
                let exotic_sys = self
                    .systems
                    .iter()
                    .filter(|s| s.owner_id == Some(emp.id) && s.has_exotics)
                    .count() as f64;
                inc.exotics += exotic_sys * 1.5;
            }
            if emp.has_tech("colonial_governors") {
                inc.unity *= 1.15;
            }
            if emp.has_tech("diplomatic_corps") {
                inc.unity *= 1.20;
            }
            if emp.has_tech("frontier_charters") {
                inc.unity *= 1.10;
            }
            if emp.has_tech("galactic_federations") {
                inc.unity *= 1.30;
                inc.research *= 1.15;
            }
            if emp.has_tech("ascension_synthesis") {
                inc.unity *= 1.25;
            }
            if emp.has_tech("galactic_hegemony") {
                inc.unity *= 1.25;
                inc.energy *= 1.15;
                inc.minerals *= 1.15;
                inc.alloys *= 1.15;
            }
            if emp.has_tech("effector_warfare") {
                inc.research *= 1.20;
            }
            if emp.has_tech("hyperspace_fold_gates") {
                inc.energy *= 1.30;
            }
            if emp.has_tech("beyond_physics_mastery") {
                inc.research *= 1.40;
                inc.exotics += 2.0;
            }
            if emp.has_tech("exotic_metamaterials") {
                inc.alloys *= 1.20;
                inc.exotics += 1.0;
            }
            if emp.has_tech("dyson_collectors") {
                inc.energy *= 1.50;
            }
            if emp.has_tech("gsv_matter_compilers") {
                inc.alloys *= 1.45;
                inc.minerals *= 1.45;
            }
            if emp.has_tech("planetary_ecumenopolis") {
                inc.energy *= 1.35;
                inc.minerals *= 1.35;
                inc.alloys *= 1.35;
                inc.research *= 1.35;
            }
            if emp.has_tech("landsraad_accords") {
                inc.unity *= 1.25;
            }
            if emp.has_tech("mind_substrate_ethics") {
                inc.research *= 1.35;
                inc.unity *= 1.35;
            }
            if emp.has_tech("culture_post_scarcity") {
                inc.unity *= 1.40;
                inc.energy *= 1.25;
                inc.minerals *= 1.25;
                inc.alloys *= 1.25;
            }
            if emp.has_tech("subliming_harmonics") {
                inc.energy *= 1.35;
                inc.minerals *= 1.35;
                inc.alloys *= 1.35;
                inc.research *= 1.35;
                inc.unity *= 1.35;
            }

            let t_mult = match emp.ascension_tier {
                1 => 1.0,
                2 => 1.6,
                3 => 2.4,
                _ => 0.0,
            };
            if t_mult > 0.0 {
                match emp.ascension {
                    AscensionPath::Psionic => {
                        inc.unity *= 1.0 + 0.22 * t_mult;
                        inc.research *= 1.0 + 0.22 * t_mult;
                    }
                    AscensionPath::Synthetic => {
                        inc.alloys *= 1.0 + 0.25 * t_mult;
                        inc.minerals *= 1.0 + 0.25 * t_mult;
                    }
                    AscensionPath::BioMastery => {
                        inc.organics *= 1.0 + 0.25 * t_mult;
                    }
                    AscensionPath::Voidborn => {
                        inc.energy *= 1.0 + 0.25 * t_mult;
                        inc.alloys *= 1.0 + 0.15 * t_mult;
                    }
                    AscensionPath::None => {}
                }
            }

            // Story Ethos / Chronicle permanent empire modifiers
            if emp.story_flags.contains("ethos_contact") {
                inc.unity *= 1.10;
            }
            if emp.story_flags.contains("ethos_belt") {
                inc.minerals *= 1.10;
                inc.alloys *= 1.10;
            }
            if emp.story_flags.contains("ethos_guild") {
                inc.energy *= 1.15;
            }
            if emp.story_flags.contains("doctrine_open_beacon") {
                inc.research *= 1.10;
            }
            if emp.story_flags.contains("minds_free") {
                inc.research *= 1.15;
                inc.unity *= 1.15;
            }
            if emp.story_flags.contains("minds_bound") {
                inc.alloys *= 1.15;
            }
            if emp.story_flags.contains("subliming_path") {
                inc.energy *= 1.25;
                inc.minerals *= 1.25;
                inc.alloys *= 1.25;
                inc.research *= 1.25;
                inc.unity *= 1.25;
            }

            // Director Leader & Active Edict / Relic Boost multipliers
            let dir_lvl = emp.leader_level(LeaderRole::Director);
            if dir_lvl > 0 {
                let dir_mult = 1.0 + 0.05 + (dir_lvl as f64) * 0.05;
                inc.energy *= dir_mult;
                inc.minerals *= dir_mult;
            }
            if emp.has_boost(EdictKind::FoundryOverdrive) {
                inc.alloys *= 1.35;
            }
            if emp.has_boost(EdictKind::ResearchGrants) {
                inc.research *= 1.35;
            }
            if emp.has_boost(EdictKind::PrecursorTriumph) {
                inc.energy *= 1.25;
                inc.minerals *= 1.25;
                inc.alloys *= 1.25;
                inc.research *= 1.25;
                inc.unity *= 1.25;
            }

            // GSV Mobile Civilization deep-space production (+4 Alloys, +6 Research per GSV)
            let gsv_count: usize = self
                .fleets
                .iter()
                .filter(|f| f.owner_id == emp.id)
                .flat_map(|f| f.units.iter())
                .filter(|u| **u == UnitClass::GSV)
                .count();
            inc.alloys += gsv_count as f64 * 4.0;
            inc.research += gsv_count as f64 * 6.0;

            // Fleet upkeep
            let total_ships: usize = self
                .fleets
                .iter()
                .filter(|f| f.owner_id == emp.id)
                .map(|f| f.units.len())
                .sum();
            let upkeep_per_ship = if emp.has_tech("imperial_logistics") { 0.6 } else { 0.8 };
            inc.energy -= total_ships as f64 * upkeep_per_ship;

            incomes.insert(emp.id, inc);
        }

        // Apply Vassal Tribute transfers
        let mut transfers: Vec<(u32, u32, f64, f64)> = vec![];
        for rel in &self.relations {
            if let RelationState::Vassal {
                overlord_id,
                vassal_id,
                tribute_rate,
                ..
            } = rel.state
            {
                if let Some(v_inc) = incomes.get(&vassal_id) {
                    let e_trib = (v_inc.energy.max(0.0)) * tribute_rate;
                    let m_trib = (v_inc.minerals.max(0.0)) * tribute_rate;
                    transfers.push((overlord_id, vassal_id, e_trib, m_trib));
                }
            }
        }
        for (overlord, vassal, e_t, m_t) in transfers {
            if let Some(v) = incomes.get_mut(&vassal) {
                v.energy -= e_t;
                v.minerals -= m_t;
            }
            if let Some(o) = incomes.get_mut(&overlord) {
                o.energy += e_t;
                o.minerals += m_t;
            }
        }

        // Compute Empire Size / Administrative Sprawl (Tall vs Wide balance!)
        let mut sprawl_data: HashMap<u32, (u32, u32, f64)> = HashMap::new();
        for emp in &self.empires {
            let sys_count = self.systems.iter().filter(|s| s.owner_id == Some(emp.id)).count() as u32;
            let planet_sprawl: u32 = self
                .planets
                .iter()
                .filter(|p| p.owner_id == Some(emp.id))
                .map(|p| if p.is_orbital || p.mind_name.is_some() { 5 } else { 10 })
                .sum();
            let size = sys_count * 2 + planet_sprawl;
            let mut cap = 35u32;
            if emp.has_tech("bureaucratic_uplinks") { cap += 15; }
            if emp.has_tech("imperial_logistics") { cap += 15; }
            if emp.has_tech("adaptive_bureaucracy") { cap += 25; }
            if emp.has_tech("galactic_hegemony") { cap += 30; }
            if emp.has_tech("imperial_memory_imago") { cap += 25; }
            if emp.has_tech("hyper_administration") { cap += 60; }
            if emp.has_tech("applied_society_i") { cap += 20; }
            let excess = size.saturating_sub(cap);
            let penalty_pct = (excess as f64) * 1.2;
            sprawl_data.insert(emp.id, (size, cap, penalty_pct));
        }

        for emp in &mut self.empires {
            if let Some(inc) = incomes.get(&emp.id) {
                emp.net_income = *inc;
            }
            if let Some(&(size, cap, pen)) = sprawl_data.get(&emp.id) {
                emp.empire_size = size;
                emp.admin_cap = cap;
                emp.sprawl_penalty_pct = pen;
            }
        }
    }

    pub fn find_path(&self, from: u32, to: u32) -> Option<Vec<u32>> {
        if from == to {
            return Some(vec![]);
        }
        let mut visited: HashSet<u32> = HashSet::new();
        let mut prev: HashMap<u32, u32> = HashMap::new();
        let mut queue = VecDeque::new();
        visited.insert(from);
        queue.push_back(from);

        while let Some(cur) = queue.pop_front() {
            if cur == to {
                let mut path = vec![];
                let mut node = to;
                while node != from {
                    path.push(node);
                    node = prev[&node];
                }
                path.reverse();
                return Some(path);
            }
            if let Some(sys) = self.systems.iter().find(|s| s.id == cur) {
                for &nbr in &sys.hyperlanes {
                    let is_hidden = self
                        .systems
                        .iter()
                        .find(|s| s.id == nbr)
                        .map(|s| s.hidden_until_precursor)
                        .unwrap_or(true);
                    if !is_hidden && visited.insert(nbr) {
                        prev.insert(nbr, cur);
                        queue.push_back(nbr);
                    }
                }
            }
        }
        None
    }
}

fn choose_governor_district(p: &Planet) -> DistrictType {
    match p.governor {
        GovernorPolicy::ForgeWorld => {
            if p.district_count(DistrictType::Mining) <= p.district_count(DistrictType::Foundry) {
                DistrictType::Mining
            } else {
                DistrictType::Foundry
            }
        }
        GovernorPolicy::ResearchSpire => {
            if p.district_count(DistrictType::Generator) <= p.district_count(DistrictType::ResearchSpire) {
                DistrictType::Generator
            } else {
                DistrictType::ResearchSpire
            }
        }
        GovernorPolicy::Extraction => {
            if p.district_count(DistrictType::Mining) <= p.district_count(DistrictType::Generator) {
                DistrictType::Mining
            } else {
                DistrictType::Generator
            }
        }
        GovernorPolicy::Balanced | GovernorPolicy::Manual => {
            let order = [
                DistrictType::Generator,
                DistrictType::Mining,
                DistrictType::Foundry,
                DistrictType::ResearchSpire,
                DistrictType::Agriculture,
            ];
            order
                .into_iter()
                .min_by_key(|d| p.district_count(*d))
                .unwrap_or(DistrictType::Generator)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_economy_and_governor_autonomy() {
        let mut galaxy = GalaxyState::new_vertical_slice();
        let initial_districts: u32 = galaxy
            .planets
            .iter()
            .filter(|p| p.owner_id == Some(1))
            .map(|p| p.total_districts())
            .sum();
        for _ in 0..15 {
            galaxy.step_tick();
        }
        // Governor should have queued & built at least one district on Terra Nova
        let total_districts: u32 = galaxy
            .planets
            .iter()
            .filter(|p| p.owner_id == Some(1))
            .map(|p| p.total_districts() + p.build_queue.len() as u32)
            .sum();
        assert!(total_districts > initial_districts);
    }

    #[test]
    fn test_fleet_encounter_spawns_and_resolves_tactical_battle() {
        let mut galaxy = GalaxyState::new_vertical_slice();
        // Peaceful start -> explicitly declare war first!
        galaxy
            .apply_command(GameCommand::DeclareWar {
                empire_id: 1,
                target_empire_id: 2,
                goal: WarGoal::ClaimSystems,
            })
            .unwrap();
        // Move Terran fleet (id 1, at sys 1) to sys 15, and Vaelor fleet (id 2, at sys 34) to sys 15
        galaxy
            .apply_command(GameCommand::MoveFleet {
                empire_id: 1,
                fleet_id: 1,
                target_system_id: 15,
            })
            .unwrap();
        galaxy
            .apply_command(GameCommand::MoveFleet {
                empire_id: 2,
                fleet_id: 2,
                target_system_id: 15,
            })
            .unwrap();

        for _ in 0..30 {
            galaxy.step_tick();
            if !galaxy.active_battles.is_empty() {
                break;
            }
        }
        assert_eq!(galaxy.active_battles.len(), 1);
        assert!(galaxy.paused, "solo mode should auto-pause on tactical battle");

        let bid = galaxy.active_battles[0].id;
        galaxy
            .apply_command(GameCommand::AutoResolveBattle {
                empire_id: 1,
                battle_id: bid,
            })
            .unwrap();
        assert!(galaxy.active_battles.is_empty());
    }
}
