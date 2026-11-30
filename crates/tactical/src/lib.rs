use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use thiserror::Error;

pub const GRID_SIZE: i32 = 7;
pub const ORBIT_SECTORS: i32 = 8; // 0..8 counter-clockwise around the central star
pub const MAX_TURNS: u32 = 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StarClass {
    RedDwarf,
    YellowMainSequence,
    BlueGiant,
    NeutronStar,
}

impl StarClass {
    pub fn ring_drifts(self, num_rings: usize) -> Vec<i32> {
        match self {
            StarClass::RedDwarf => vec![2, 1, 0, 0][..num_rings].to_vec(),
            StarClass::YellowMainSequence => vec![2, 1, 1, 0][..num_rings].to_vec(),
            StarClass::BlueGiant => vec![3, 2, 1, 0][..num_rings].to_vec(),
            StarClass::NeutronStar => vec![3, 2, 0, 0][..num_rings].to_vec(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BodyKind {
    Terrestrial,
    GasGiant,
    IceWorld,
    Barren,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrbitalBody {
    pub name: String,
    pub kind: BodyKind,
    pub ring: i32,
    pub sector: i32,
    pub moons: u32,
    pub color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemLayout {
    pub star_class: StarClass,
    pub num_rings: i32, // 3 or 4 concentric orbital rings
    pub ring_drifts: Vec<i32>,
    pub bodies: Vec<OrbitalBody>,
}

impl SystemLayout {
    pub fn generate(system_name: &str, seed: u64) -> Self {
        let mut s = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let mut next = || {
            s = s
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            s
        };

        let star_class = match next() % 4 {
            0 => StarClass::RedDwarf,
            1 => StarClass::YellowMainSequence,
            2 => StarClass::BlueGiant,
            _ => StarClass::NeutronStar,
        };
        let num_rings: i32 = if next() % 2 == 0 { 3 } else { 4 };
        let ring_drifts = star_class.ring_drifts(num_rings as usize);

        let num_planets = 1 + (next() % 4) as usize; // 1 to 4 planets per system
        let numerals = ["I", "II", "III", "IV"];
        let mut bodies = Vec::new();
        let mut used = Vec::new();

        for i in 0..num_planets {
            let ring = (i as i32) % num_rings;
            let mut sector = (next() % ORBIT_SECTORS as u64) as i32;
            while used.contains(&(ring, sector)) {
                sector = (sector + 1) % ORBIT_SECTORS;
            }
            used.push((ring, sector));

            let kind = if ring == 0 {
                if next() % 2 == 0 { BodyKind::Barren } else { BodyKind::Terrestrial }
            } else if ring == num_rings - 1 {
                if next() % 2 == 0 { BodyKind::IceWorld } else { BodyKind::GasGiant }
            } else {
                match next() % 3 {
                    0 => BodyKind::Terrestrial,
                    1 => BodyKind::GasGiant,
                    _ => BodyKind::Barren,
                }
            };

            let moons = match kind {
                BodyKind::GasGiant => 1 + (next() % 3) as u32, // 1–3 moons
                BodyKind::Terrestrial | BodyKind::IceWorld => (next() % 3) as u32, // 0–2 moons
                BodyKind::Barren => (next() % 2) as u32, // 0–1 moon
            };

            let color = match kind {
                BodyKind::Terrestrial => "#38bdf8",
                BodyKind::GasGiant => "#f59e0b",
                BodyKind::IceWorld => "#a5f3fc",
                BodyKind::Barren => "#94a3b8",
            }
            .to_string();

            bodies.push(OrbitalBody {
                name: format!("{} {}", system_name, numerals[i]),
                kind,
                ring,
                sector,
                moons,
                color,
            });
        }

        Self {
            star_class,
            num_rings,
            ring_drifts,
            bodies,
        }
    }
}

#[derive(Debug, Error)]
pub enum TacticalError {
    #[error("battle is already finished")]
    BattleFinished,
    #[error("not your turn")]
    WrongTurn,
    #[error("unit {0} not found")]
    UnitNotFound(u32),
    #[error("unit already moved this turn")]
    AlreadyMoved,
    #[error("unit already acted this turn")]
    AlreadyActed,
    #[error("insufficient delta-v (need {0}, have {1})")]
    InsufficientDeltaV(i32, i32),
    #[error("invalid target position ({0}, {1})")]
    InvalidTarget(i32, i32),
    #[error("ability not available")]
    AbilityUnavailable,
}

/// For Ground combat: x in 0..7, y in 0..7.
/// For Space orbital combat: x = sector (0..8), y = ring (0 = Low, 1 = Mid, 2 = High).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Pos {
    pub x: i32,
    pub y: i32,
}

impl Pos {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn in_bounds_for(self, mode: BattleMode, num_rings: i32) -> bool {
        match mode {
            BattleMode::Ground => self.x >= 0 && self.x < GRID_SIZE && self.y >= 0 && self.y < GRID_SIZE,
            BattleMode::Space => self.x >= 0 && self.x < ORBIT_SECTORS && self.y >= 0 && self.y < num_rings,
        }
    }

    pub fn wrap_sector(sector: i32) -> i32 {
        ((sector % ORBIT_SECTORS) + ORBIT_SECTORS) % ORBIT_SECTORS
    }

    pub fn distance(self, other: Pos, mode: BattleMode) -> i32 {
        match mode {
            BattleMode::Ground => (self.x - other.x).abs() + (self.y - other.y).abs(),
            BattleMode::Space => {
                let raw_s = (self.x - other.x).abs();
                let sector_dist = raw_s.min(ORBIT_SECTORS - raw_s);
                let ring_dist = (self.y - other.y).abs();
                sector_dist + ring_dist
            }
        }
    }

    pub fn neighbors(self, mode: BattleMode, num_rings: i32) -> Vec<Pos> {
        match mode {
            BattleMode::Ground => [(0, -1), (0, 1), (-1, 0), (1, 0)]
                .into_iter()
                .map(|(dx, dy)| Pos::new(self.x + dx, self.y + dy))
                .filter(|p| p.in_bounds_for(BattleMode::Ground, num_rings))
                .collect(),
            BattleMode::Space => {
                let mut res = vec![
                    Pos::new(Pos::wrap_sector(self.x + 1), self.y),
                    Pos::new(Pos::wrap_sector(self.x - 1), self.y),
                ];
                if self.y > 0 {
                    res.push(Pos::new(self.x, self.y - 1));
                }
                if self.y + 1 < num_rings {
                    res.push(Pos::new(self.x, self.y + 1));
                }
                res
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BattleMode {
    Space,
    Ground,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Terrain {
    // Space orbital terrain
    Open,
    Asteroid,    // Impassable debris field; knockback collision deals +2 dmg
    Nebula,      // Cover: -1 incoming damage
    GravityWell, // High-flux eddy: +1 Δv to burn out
    Station,     // Orbital Station objective (+1 VP/turn)
    // Ground terrain features
    Plains,
    Ridge,           // Elevated terrain
    Mountain,        // Impassable peak
    City,            // +2 defense cover, +1 VP/turn
    MilitaryBase,    // +2 defense cover, +1 HP regen/turn, +1 VP/turn
    Strongpoint,     // +3 defense cover, counter-fires 1 dmg at adjacent attackers
    ShieldGenerator, // Projects a radius-2 Planetary Shield Dome blocking Orbital Bombardment
}

impl Terrain {
    pub fn is_passable(self) -> bool {
        !matches!(self, Terrain::Asteroid | Terrain::Mountain)
    }

    pub fn cover_value(self) -> i32 {
        match self {
            Terrain::Nebula => 1,
            Terrain::City | Terrain::MilitaryBase => 2,
            Terrain::Strongpoint => 3,
            Terrain::ShieldGenerator => 1,
            _ => 0,
        }
    }

    pub fn is_objective(self) -> bool {
        matches!(
            self,
            Terrain::Station | Terrain::City | Terrain::MilitaryBase | Terrain::Strongpoint
        )
    }

    pub fn orbital_drift(ring: i32) -> i32 {
        match ring {
            0 => 2, // Low orbit: fast prograde drift (+2 sectors/turn)
            1 => 1, // Mid orbit: steady drift (+1 sector/turn)
            _ => 0, // High orbit: geostationary staging
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum UnitClass {
    Corvette,
    Cruiser,
    Artillery,
    Carrier,
    Dreadnought,
    GSV,
    Infantry,
    Armor,
    SiegeArtillery,
    Specialist,
}

impl UnitClass {
    pub fn base_stats(self) -> (i32, i32, i32, i32, i32, i32) {
        // (max_hp, move_or_dv_max, dv_regen, min_range, max_range, base_attack)
        match self {
            UnitClass::Corvette => (6, 6, 2, 1, 2, 2),
            UnitClass::Cruiser => (11, 4, 1, 1, 2, 3),
            UnitClass::Artillery => (6, 4, 1, 2, 4, 3),
            UnitClass::Carrier => (9, 4, 1, 1, 3, 2),
            UnitClass::Dreadnought => (16, 3, 1, 1, 3, 5),
            UnitClass::GSV => (18, 4, 2, 1, 3, 4),
            UnitClass::Infantry => (8, 3, 0, 1, 2, 2),
            UnitClass::Armor => (12, 2, 0, 1, 2, 3),
            UnitClass::SiegeArtillery => (7, 2, 0, 2, 4, 3),
            UnitClass::Specialist => (9, 3, 0, 1, 3, 3),
        }
    }

    pub fn signature_name(self) -> &'static str {
        match self {
            UnitClass::Corvette => "Flank Thrust (Push Orbit)",
            UnitClass::Cruiser => "Aegis Guard (+2 Shield Aura)",
            UnitClass::Artillery => "Rail Salvo (Push Orbit)",
            UnitClass::Carrier => "Effector Screen (Drain Δv)",
            UnitClass::Dreadnought => "Flagship Broadside (Heavy Push + Aura)",
            UnitClass::GSV => "Displacer Strike (Teleport Push + Field Aura)",
            UnitClass::Infantry => "Entrench (+2 Shield)",
            UnitClass::Armor => "Breach Charge (Push & Crack)",
            UnitClass::SiegeArtillery => "Bunker Buster (Ignores Cover)",
            UnitClass::Specialist => "Precision Disrupt (Ignores Cover & Slows)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AscensionPower {
    None,
    PsionicShift,
    SyntheticBoost,
    BioRegen,
    VoidAnchor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StandingDoctrine {
    Aggressive,
    Defensive,
    HitAndRun,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FleetStructure {
    /// Swarm & Carrier Doctrine: many agile Corvettes + Carriers (up to 6 units, +1 Δv for small/carrier hulls)
    SwarmCarriers,
    /// Battleline Cruiser Doctrine: disciplined Cruisers + Artillery wall (+2 HP & +1 Shield for line hulls)
    LineCruisers,
    /// Capital Titan Doctrine: heavy Dreadnoughts & GSVs (+4 HP & +2 Attack for capital hulls)
    CapitalTitans,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WeaponDoctrine {
    /// Directed Energy Beams: slices ReactiveArmor (+2) & Swarm evasion (+1), resisted by Shields (-1)
    Energy,
    /// Guided Missiles / Torpedoes: +1 Max Range, overwhelms Shields (+2), intercepted by PointDefense (-2)
    Missiles,
    /// Self-Replicating Nanotech: dissolves ReactiveArmor (+2) & heals +1 HP on hit, weakened by PhaseCloak (-1)
    Nanotech,
    /// Antimatter Warheads: shatters Shields (+2) & CapitalTitans (+2), overkill-wasted on Swarm (-1) & PhaseCloak (-2)
    Antimatter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DefenseDoctrine {
    /// Energy Shields: +3 starting Shield, resists Energy (-1), vulnerable to Missiles (+2) & Antimatter (+2)
    Shields,
    /// Reactive Armor: +3 Max HP, resists Missiles (-1) & Antimatter (-1), vulnerable to Energy (+2) & Nanotech (+2)
    ReactiveArmor,
    /// Point-Defense & ECM: intercepts Missiles (-2) & SwarmCarriers (-1), vulnerable to Energy (+1) & Antimatter (+1)
    PointDefense,
    /// Phase-Cloak Fields: +1 Δv, evades Antimatter (-2) & Nanotech (-1), vulnerable to Energy (+1) & Missiles (+1)
    PhaseCloak,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MilitaryDoctrine {
    pub structure: FleetStructure,
    pub weapon: WeaponDoctrine,
    pub defense: DefenseDoctrine,
    /// 0 = Pre-Ascension, 1..=3 = Ascension Tier
    pub ascension_tier: u8,
    /// Count of Post-Ascension Tier 5+ Supremacy techs unlocked
    pub post_ascension_techs: u8,
    /// True while empire is mid-retool after switching doctrine (severe combat penalty)
    pub refitting: bool,
}

impl Default for MilitaryDoctrine {
    fn default() -> Self {
        Self {
            structure: FleetStructure::LineCruisers,
            weapon: WeaponDoctrine::Energy,
            defense: DefenseDoctrine::Shields,
            ascension_tier: 0,
            post_ascension_techs: 0,
            refitting: false,
        }
    }
}

impl MilitaryDoctrine {
    pub fn post_ascension_power(&self) -> i32 {
        (self.ascension_tier as i32) + (self.post_ascension_techs as i32) * 2
    }

    pub fn is_post_ascension(&self) -> bool {
        self.ascension_tier >= 2 || self.post_ascension_techs >= 1
    }

    /// Computes asymmetric weapon-vs-defense & structure modifier for an attack.
    /// Post-Ascension empires bypass pre-ascension mitigations and overwhelm pre-ascension hulls.
    pub fn matchup_modifier(&self, defender: &MilitaryDoctrine, defender_class: UnitClass) -> (i32, Option<&'static str>) {
        let atk_asc = self.post_ascension_power();
        let def_asc = defender.post_ascension_power();
        let asc_gap = atk_asc - def_asc;

        // Post-Ascension dominance: ignores pre-ascension defensive counters and adds supremacy damage!
        if self.is_post_ascension() && !defender.is_post_ascension() {
            let supremacy = (2 + asc_gap).clamp(3, 8);
            return (supremacy, Some("Post-Ascension Supremacy"));
        }

        let mut mod_dmg = 0;
        let mut label: Option<&'static str> = None;

        // Weapon vs Defense matrix
        match (self.weapon, defender.defense) {
            (WeaponDoctrine::Energy, DefenseDoctrine::ReactiveArmor) => { mod_dmg += 2; label = Some("Energy melts Armor +2"); }
            (WeaponDoctrine::Energy, DefenseDoctrine::Shields) => { mod_dmg -= 1; label = Some("Shields absorb Energy -1"); }
            (WeaponDoctrine::Energy, DefenseDoctrine::PointDefense) => { mod_dmg += 1; label = Some("Beams bypass PD +1"); }
            (WeaponDoctrine::Energy, DefenseDoctrine::PhaseCloak) => { mod_dmg += 1; label = Some("Wide-beam tracks Cloak +1"); }

            (WeaponDoctrine::Missiles, DefenseDoctrine::Shields) => { mod_dmg += 2; label = Some("Missiles overload Shields +2"); }
            (WeaponDoctrine::Missiles, DefenseDoctrine::PointDefense) => { mod_dmg -= 2; label = Some("PD intercepts Missiles -2"); }
            (WeaponDoctrine::Missiles, DefenseDoctrine::ReactiveArmor) => { mod_dmg -= 1; label = Some("Armor blunts Missiles -1"); }
            (WeaponDoctrine::Missiles, DefenseDoctrine::PhaseCloak) => { mod_dmg += 1; label = Some("Smart seekers track Cloak +1"); }

            (WeaponDoctrine::Nanotech, DefenseDoctrine::ReactiveArmor) => { mod_dmg += 2; label = Some("Nanites dissolve Armor +2"); }
            (WeaponDoctrine::Nanotech, DefenseDoctrine::PhaseCloak) => { mod_dmg -= 1; label = Some("Phase-shift sheds Nanites -1"); }
            (WeaponDoctrine::Nanotech, DefenseDoctrine::Shields) => { mod_dmg += 1; label = Some("Nanites seep Shields +1"); }
            (WeaponDoctrine::Nanotech, DefenseDoctrine::PointDefense) => { mod_dmg -= 1; label = Some("ECM disrupts Nanites -1"); }

            (WeaponDoctrine::Antimatter, DefenseDoctrine::Shields) => { mod_dmg += 2; label = Some("Antimatter cracks Shields +2"); }
            (WeaponDoctrine::Antimatter, DefenseDoctrine::PointDefense) => { mod_dmg += 1; label = Some("Warheads pierce PD +1"); }
            (WeaponDoctrine::Antimatter, DefenseDoctrine::ReactiveArmor) => { mod_dmg -= 1; label = Some("Heavy Armor cushions blast -1"); }
            (WeaponDoctrine::Antimatter, DefenseDoctrine::PhaseCloak) => { mod_dmg -= 2; label = Some("Phase-Cloak dodges Antimatter -2"); }
        }

        // Weapon vs Fleet Structure / Hull Class nuances
        match (self.weapon, defender.structure) {
            (WeaponDoctrine::Antimatter, FleetStructure::CapitalTitans) => { mod_dmg += 1; }
            (WeaponDoctrine::Antimatter, FleetStructure::SwarmCarriers) => { mod_dmg -= 1; }
            (WeaponDoctrine::Energy, FleetStructure::SwarmCarriers) => { mod_dmg += 1; }
            _ => {}
        }
        if matches!(defender_class, UnitClass::Dreadnought | UnitClass::GSV)
            && self.weapon == WeaponDoctrine::Antimatter
        {
            mod_dmg += 1;
        }
        if self.structure == FleetStructure::SwarmCarriers && defender.defense == DefenseDoctrine::PointDefense {
            mod_dmg -= 1;
        }

        // If defender is Post-Ascension and attacker is Pre-Ascension, pre-ascension weapons barely scratch!
        if defender.is_post_ascension() && !self.is_post_ascension() {
            return (-3, Some("Resisted by Post-Ascension Field"));
        }

        (mod_dmg, label)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Team {
    Attacker,
    Defender,
}

impl Team {
    pub fn opponent(self) -> Self {
        match self {
            Team::Attacker => Team::Defender,
            Team::Defender => Team::Attacker,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TacticalUnit {
    pub id: u32,
    pub team: Team,
    pub empire_id: u32,
    pub class: UnitClass,
    pub pos: Pos,
    pub hp: i32,
    pub max_hp: i32,
    pub shield: i32,
    pub attack: i32,
    pub move_range: i32,
    pub delta_v: i32,
    pub max_delta_v: i32,
    pub dv_regen: i32,
    pub min_range: i32,
    pub max_range: i32,
    pub moved: bool,
    pub acted: bool,
    pub slowed: bool,
    pub overclocked: bool,
}

impl TacticalUnit {
    pub fn new(
        id: u32,
        team: Team,
        empire_id: u32,
        class: UnitClass,
        pos: Pos,
        tech_attack_bonus: i32,
        tech_hp_bonus: i32,
    ) -> Self {
        let (hp, mv_dv, dv_regen, min_r, max_r, atk) = class.base_stats();
        Self {
            id,
            team,
            empire_id,
            class,
            pos,
            hp: hp + tech_hp_bonus,
            max_hp: hp + tech_hp_bonus,
            shield: 0,
            attack: atk + tech_attack_bonus,
            move_range: mv_dv,
            delta_v: mv_dv,
            max_delta_v: mv_dv,
            dv_regen,
            min_range: min_r,
            max_range: max_r,
            moved: false,
            acted: false,
            slowed: false,
            overclocked: false,
        }
    }

    pub fn effective_move(&self) -> i32 {
        if self.slowed {
            (self.move_range - 1).max(1)
        } else {
            self.move_range
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FleetBlueprint {
    pub empire_id: u32,
    pub units: Vec<UnitClass>,
    pub tech_attack_bonus: i32,
    pub tech_hp_bonus: i32,
    pub ascension: AscensionPower,
    pub doctrine: StandingDoctrine,
    #[serde(default)]
    pub military: MilitaryDoctrine,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct ReachableTile {
    pub pos: Pos,
    pub cost: i32, // Delta-V cost in Space, movement cost in Ground
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TacticalAction {
    Move { unit_id: u32, to: Pos },
    Attack { unit_id: u32, target: Pos },
    Signature { unit_id: u32, target: Pos },
    Ascension { unit_id: u32, target: Pos },
    OrbitalBombard { target: Pos },
    Brace { unit_id: u32 },
    EndTurn,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionPreview {
    pub valid: bool,
    pub summary: String,
    pub base_damage: i32,
    pub flank_bonus: i32,
    pub elevation_or_orbit_bonus: i32,
    pub cover_reduction: i32,
    pub collision_damage: i32,
    pub total_damage: i32,
    pub push_to: Option<Pos>,
    pub blocked_by_shield: bool,
    pub will_destroy: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BattleOutcome {
    pub winner: Team,
    pub winner_empire_id: u32,
    pub loser_empire_id: u32,
    pub attacker_survivors: Vec<UnitClass>,
    pub defender_survivors: Vec<UnitClass>,
    pub attacker_vp: u32,
    pub defender_vp: u32,
    pub turns_played: u32,
    pub planet_devastation: f64,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShieldDome {
    pub pos: Pos,
    pub hp: i32,
    pub max_hp: i32,
    pub radius: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TelegraphKind {
    SolarFlare,
    Gridfire,
    SiegeMortar,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelegraphedStrike {
    pub kind: TelegraphKind,
    pub target: Pos,
    pub damage: i32,
    pub source_team: Option<Team>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TacticalState {
    pub id: u32,
    pub system_id: u32,
    pub planet_id: Option<u32>,
    pub system_name: String,
    pub mode: BattleMode,
    pub turn: u32,
    pub max_turns: u32,
    pub active_team: Team,
    pub attacker_empire_id: u32,
    pub defender_empire_id: u32,
    pub attacker_ascension: AscensionPower,
    pub defender_ascension: AscensionPower,
    #[serde(default)]
    pub attacker_doctrine: MilitaryDoctrine,
    #[serde(default)]
    pub defender_doctrine: MilitaryDoctrine,
    pub attacker_ascension_used: bool,
    pub defender_ascension_used: bool,
    pub orbital_bombardments_left: u32,
    pub orbital_bombardment_used_this_turn: bool,
    pub shield_domes: Vec<ShieldDome>,
    pub telegraphed_strikes: Vec<TelegraphedStrike>,
    pub system_layout: Option<SystemLayout>,
    pub planet_devastation: f64,
    pub attacker_vp: u32,
    pub defender_vp: u32,
    /// For Space: [ring 0..3][sector 0..8]. For Ground: [y 0..7][x 0..7].
    pub grid: Vec<Vec<Terrain>>,
    /// Elevation map (Ground: 0 = Lowland, 1 = Ridge, 2 = Peak; Space: ring index 0..2).
    pub elevation: Vec<Vec<i32>>,
    pub units: Vec<TacticalUnit>,
    pub log: Vec<String>,
    pub outcome: Option<BattleOutcome>,
}

impl TacticalState {
    pub fn new(
        id: u32,
        system_id: u32,
        planet_id: Option<u32>,
        system_name: String,
        mode: BattleMode,
        seed: u64,
        system_layout: Option<SystemLayout>,
        attacker: &FleetBlueprint,
        defender: &FleetBlueprint,
    ) -> Self {
        let layout = if mode == BattleMode::Space {
            Some(system_layout.unwrap_or_else(|| SystemLayout::generate(&system_name, seed)))
        } else {
            None
        };
        let num_rings = layout.as_ref().map(|l| l.num_rings).unwrap_or(3);
        let (grid, elevation, shield_domes) = generate_map(mode, seed, num_rings);
        let mut units = Vec::new();
        let mut next_id = 1u32;

        let outer = num_rings - 1;
        let mid = (num_rings - 2).max(0);
        let (atk_spawns, def_spawns): (Vec<Pos>, Vec<Pos>) = match mode {
            BattleMode::Space => (
                vec![
                    Pos::new(4, outer),
                    Pos::new(5, mid),
                    Pos::new(3, mid),
                    Pos::new(5, outer),
                    Pos::new(3, outer),
                    Pos::new(4, mid),
                ],
                vec![
                    Pos::new(0, outer),
                    Pos::new(1, mid),
                    Pos::new(7, mid),
                    Pos::new(1, outer),
                    Pos::new(7, outer),
                    Pos::new(0, mid),
                ],
            ),
            BattleMode::Ground => (
                vec![
                    Pos::new(0, 3),
                    Pos::new(0, 2),
                    Pos::new(0, 4),
                    Pos::new(1, 1),
                    Pos::new(1, 5),
                    Pos::new(1, 3),
                ],
                vec![
                    Pos::new(5, 3),
                    Pos::new(4, 2),
                    Pos::new(4, 4),
                    Pos::new(6, 2),
                    Pos::new(6, 4),
                    Pos::new(5, 2),
                ],
            ),
        };

        let apply_doctrine_stats = |u: &mut TacticalUnit, doc: &MilitaryDoctrine, is_space: bool| {
            if is_space {
                // Fleet Structure hull bonuses
                match doc.structure {
                    FleetStructure::SwarmCarriers => {
                        if matches!(u.class, UnitClass::Corvette | UnitClass::Carrier) {
                            u.delta_v += 1;
                            u.max_delta_v += 1;
                            u.hp += 1;
                            u.max_hp += 1;
                        }
                    }
                    FleetStructure::LineCruisers => {
                        if matches!(u.class, UnitClass::Cruiser | UnitClass::Artillery) {
                            u.hp += 2;
                            u.max_hp += 2;
                            u.shield += 1;
                        }
                    }
                    FleetStructure::CapitalTitans => {
                        if matches!(u.class, UnitClass::Dreadnought | UnitClass::GSV) {
                            u.hp += 4;
                            u.max_hp += 4;
                            u.attack += 2;
                        }
                    }
                }
                // Weapon range / properties
                if doc.weapon == WeaponDoctrine::Missiles {
                    u.max_range += 1;
                }
                // Defensive system baseline
                match doc.defense {
                    DefenseDoctrine::Shields => {
                        u.shield += 3;
                    }
                    DefenseDoctrine::ReactiveArmor => {
                        u.hp += 3;
                        u.max_hp += 3;
                    }
                    DefenseDoctrine::PointDefense => {
                        u.shield += 1;
                        u.hp += 1;
                        u.max_hp += 1;
                    }
                    DefenseDoctrine::PhaseCloak => {
                        u.delta_v += 1;
                        u.max_delta_v += 1;
                        u.shield += 1;
                    }
                }
            }
            // Post-Ascension Supremacy hull & shield leap
            if doc.is_post_ascension() {
                let p = doc.post_ascension_power();
                u.hp += (p * 2).min(12);
                u.max_hp += (p * 2).min(12);
                u.shield += (p + 2).min(8);
                u.attack += (p / 2 + 1).min(5);
            }
            // Active Doctrine Refit vulnerability penalty!
            if doc.refitting {
                u.attack = (u.attack - 2).max(1);
                u.hp = (u.hp - 2).max(2);
                u.max_hp = (u.max_hp - 2).max(2);
                u.shield = (u.shield - 1).max(0);
            }
        };

        let atk_cap = if mode == BattleMode::Space && attacker.military.structure == FleetStructure::SwarmCarriers { 6 } else { 5 };
        for (i, class) in attacker.units.iter().take(atk_cap).enumerate() {
            let pos = find_open_spawn(&grid, atk_spawns[i], mode, num_rings);
            let mut u = TacticalUnit::new(
                next_id,
                Team::Attacker,
                attacker.empire_id,
                *class,
                pos,
                attacker.tech_attack_bonus,
                attacker.tech_hp_bonus,
            );
            apply_doctrine_stats(&mut u, &attacker.military, mode == BattleMode::Space);
            units.push(u);
            next_id += 1;
        }

        let def_cap = if mode == BattleMode::Space && defender.military.structure == FleetStructure::SwarmCarriers { 6 } else { 5 };
        for (i, class) in defender.units.iter().take(def_cap).enumerate() {
            let pos = find_open_spawn(&grid, def_spawns[i], mode, num_rings);
            let mut u = TacticalUnit::new(
                next_id,
                Team::Defender,
                defender.empire_id,
                *class,
                pos,
                defender.tech_attack_bonus,
                defender.tech_hp_bonus,
            );
            // Defender home-orbit (+2) / entrenched ground fortification (+3) bonus on Turn 1
            u.shield = if mode == BattleMode::Ground { 3 } else { 2 };
            apply_doctrine_stats(&mut u, &defender.military, mode == BattleMode::Space);
            units.push(u);
            next_id += 1;
        }

        let intro = match mode {
            BattleMode::Space => {
                let l = layout.as_ref().unwrap();
                let drifts: Vec<String> = l.ring_drifts.iter().map(|d| format!("+{}", d)).collect();
                let total_moons: u32 = l.bodies.iter().map(|b| b.moons).sum();
                format!(
                    "Orbital battle in {} ({:?}, {} planets, {} moons)! Custom ring drift: [{}]. Gas Giants grant Δv Slingshots; Moons grant Lunar Cover!",
                    system_name,
                    l.star_class,
                    l.bodies.len(),
                    total_moons,
                    drifts.join("/")
                )
            }
            BattleMode::Ground => format!(
                "Planetary invasion of {}! Defenders hold fortified Cities & Strongpoints under a Planetary Shield Dome. Destroy Shield Generators to unleash Orbital Bombardment!",
                system_name
            ),
        };

        Self {
            id,
            system_id,
            planet_id,
            system_name,
            mode,
            turn: 1,
            max_turns: MAX_TURNS,
            active_team: Team::Attacker,
            attacker_empire_id: attacker.empire_id,
            defender_empire_id: defender.empire_id,
            attacker_ascension: attacker.ascension,
            defender_ascension: defender.ascension,
            attacker_doctrine: attacker.military,
            defender_doctrine: defender.military,
            attacker_ascension_used: false,
            defender_ascension_used: false,
            orbital_bombardments_left: if mode == BattleMode::Ground { 3 } else { 0 },
            orbital_bombardment_used_this_turn: false,
            shield_domes,
            telegraphed_strikes: vec![],
            system_layout: layout,
            planet_devastation: 0.0,
            attacker_vp: 0,
            defender_vp: 0,
            grid,
            elevation,
            units,
            log: vec![intro],
            outcome: None,
        }
    }

    /// Special Circumstances Sabotage: knocks out all Planetary Shield Domes before landing!
    pub fn sabotage_planetary_shields(&mut self) {
        if self.mode != BattleMode::Ground {
            return;
        }
        for dome in &mut self.shield_domes {
            dome.hp = 0;
            self.grid[dome.pos.y as usize][dome.pos.x as usize] = Terrain::Plains;
        }
        self.log.push(
            "SPECIAL CIRCUMSTANCES SABOTAGE: Planetary Shield Generator disabled prior to drop! Orbital Bombardment cleared hot!"
                .into(),
        );
    }

    pub fn num_rings(&self) -> i32 {
        self.system_layout.as_ref().map(|l| l.num_rings).unwrap_or(3)
    }

    pub fn ring_drift(&self, ring: i32) -> i32 {
        self.system_layout
            .as_ref()
            .and_then(|l| l.ring_drifts.get(ring as usize).copied())
            .unwrap_or_else(|| Terrain::orbital_drift(ring))
    }

    pub fn body_at(&self, pos: Pos) -> Option<&OrbitalBody> {
        self.system_layout
            .as_ref()?
            .bodies
            .iter()
            .find(|b| b.ring == pos.y && b.sector == pos.x)
    }

    pub fn terrain_at(&self, pos: Pos) -> Terrain {
        self.grid[pos.y as usize][pos.x as usize]
    }

    pub fn elevation_at(&self, pos: Pos) -> i32 {
        self.elevation[pos.y as usize][pos.x as usize]
    }

    pub fn unit_at(&self, pos: Pos) -> Option<&TacticalUnit> {
        self.units.iter().find(|u| u.hp > 0 && u.pos == pos)
    }

    pub fn unit_by_id(&self, id: u32) -> Option<&TacticalUnit> {
        self.units.iter().find(|u| u.hp > 0 && u.id == id)
    }

    pub fn is_shielded_from_orbit(&self, pos: Pos) -> bool {
        if self.mode != BattleMode::Ground {
            return false;
        }
        self.shield_domes
            .iter()
            .any(|d| d.hp > 0 && d.pos.distance(pos, BattleMode::Ground) <= d.radius)
    }

    pub fn reachable_tiles(&self, unit_id: u32) -> Vec<ReachableTile> {
        let Some(unit) = self.unit_by_id(unit_id) else {
            return vec![];
        };
        if unit.moved {
            return vec![];
        }

        let num_rings = self.num_rings();
        match self.mode {
            BattleMode::Space => {
                // Orbital mechanics: budget is unit.delta_v (capped to 4 per turn burn for readability)
                let budget = unit.delta_v.min(4);
                let mut best: HashMap<Pos, i32> = HashMap::new();
                let mut queue = VecDeque::new();
                best.insert(unit.pos, 0);
                queue.push_back((unit.pos, 0));

                while let Some((cur, cost)) = queue.pop_front() {
                    let has_slingshot = self
                        .body_at(cur)
                        .map(|b| b.kind == BodyKind::GasGiant || b.moons >= 2)
                        .unwrap_or(false);
                    for next in cur.neighbors(BattleMode::Space, num_rings) {
                        let t = self.terrain_at(next);
                        if !t.is_passable() || self.unit_at(next).is_some() {
                            continue;
                        }
                        // Ring change (Hohmann transfer) costs 2 Δv, or 1 Δv via Planetary Gravity Slingshot!
                        let ring_cost = if has_slingshot { 1 } else { 2 };
                        let step_cost = if next.y != cur.y { ring_cost } else { 1 }
                            + if self.terrain_at(cur) == Terrain::GravityWell { 1 } else { 0 };
                        let next_cost = cost + step_cost;
                        if next_cost <= budget {
                            let prev = best.get(&next).copied().unwrap_or(i32::MAX);
                            if next_cost < prev {
                                best.insert(next, next_cost);
                                queue.push_back((next, next_cost));
                            }
                        }
                    }
                }
                best.remove(&unit.pos);
                best.into_iter()
                    .map(|(pos, cost)| ReachableTile { pos, cost })
                    .collect()
            }
            BattleMode::Ground => {
                let max_cost = unit.effective_move();
                let mut best: HashMap<Pos, i32> = HashMap::new();
                let mut queue = VecDeque::new();
                best.insert(unit.pos, 0);
                queue.push_back((unit.pos, 0));

                while let Some((cur, cost)) = queue.pop_front() {
                    for next in cur.neighbors(BattleMode::Ground, num_rings) {
                        let t = self.terrain_at(next);
                        if !t.is_passable() || self.unit_at(next).is_some() {
                            continue;
                        }
                        // Uphill costs +1 extra movement
                        let uphill = if self.elevation_at(next) > self.elevation_at(cur) { 1 } else { 0 };
                        let next_cost = cost + 1 + uphill;
                        if next_cost <= max_cost {
                            let prev = best.get(&next).copied().unwrap_or(i32::MAX);
                            if next_cost < prev {
                                best.insert(next, next_cost);
                                queue.push_back((next, next_cost));
                            }
                        }
                    }
                }
                best.remove(&unit.pos);
                best.into_iter()
                    .map(|(pos, cost)| ReachableTile { pos, cost })
                    .collect()
            }
        }
    }

    fn is_flanked(&self, attacker: &TacticalUnit, target: &TacticalUnit) -> bool {
        self.units.iter().any(|ally| {
            ally.hp > 0
                && ally.team == attacker.team
                && ally.id != attacker.id
                && ally.pos.distance(target.pos, self.mode) == 1
        })
    }

    fn push_destination(&self, from: Pos, target: Pos) -> (Option<Pos>, bool) {
        let dest = match self.mode {
            BattleMode::Space => {
                // Push either radially outward/inward or prograde along ring
                if target.y != from.y {
                    let dy = (target.y - from.y).signum();
                    Pos::new(target.x, target.y + dy)
                } else {
                    let raw = (target.x - from.x + ORBIT_SECTORS) % ORBIT_SECTORS;
                    let dir = if raw <= ORBIT_SECTORS / 2 { 1 } else { -1 };
                    Pos::new(Pos::wrap_sector(target.x + dir), target.y)
                }
            }
            BattleMode::Ground => {
                let dx = (target.x - from.x).signum();
                let dy = (target.y - from.y).signum();
                let (px, py) = if (target.x - from.x).abs() >= (target.y - from.y).abs() {
                    (dx, 0)
                } else {
                    (0, dy)
                };
                Pos::new(target.x + px, target.y + py)
            }
        };

        if !dest.in_bounds_for(self.mode, self.num_rings()) {
            return (None, true);
        }
        if !self.terrain_at(dest).is_passable() || self.unit_at(dest).is_some() {
            return (None, true);
        }
        (Some(dest), false)
    }

    pub fn preview_action(&self, action: &TacticalAction) -> ActionPreview {
        match action {
            TacticalAction::OrbitalBombard { target } => {
                if self.mode != BattleMode::Ground {
                    return invalid_preview("Orbital Bombardment is only available in Ground Combat");
                }
                if self.orbital_bombardments_left == 0 || self.orbital_bombardment_used_this_turn {
                    return invalid_preview("No Orbital Bombardment available this turn");
                }
                if !target.in_bounds_for(BattleMode::Ground, self.num_rings()) {
                    return invalid_preview("Target out of bounds");
                }
                let shielded = self.is_shielded_from_orbit(*target);
                if shielded {
                    return ActionPreview {
                        valid: true,
                        summary: "BLOCKED by Planetary Shield Dome! Destroy Shield Generator first.".into(),
                        base_damage: 4,
                        flank_bonus: 0,
                        elevation_or_orbit_bonus: 0,
                        cover_reduction: 4,
                        collision_damage: 0,
                        total_damage: 0,
                        push_to: None,
                        blocked_by_shield: true,
                        will_destroy: false,
                    };
                }
                let dmg = 6;
                let will_destroy = self
                    .unit_at(*target)
                    .map(|u| dmg >= u.hp)
                    .unwrap_or(false);
                ActionPreview {
                    valid: true,
                    summary: format!(
                        "Orbital Strike: {} dmg (pierces shields & cracks fortifications){}",
                        dmg,
                        if will_destroy { " · DESTROY" } else { "" }
                    ),
                    base_damage: dmg,
                    flank_bonus: 0,
                    elevation_or_orbit_bonus: 0,
                    cover_reduction: 0,
                    collision_damage: 0,
                    total_damage: dmg,
                    push_to: None,
                    blocked_by_shield: false,
                    will_destroy,
                }
            }
            TacticalAction::Attack { unit_id, target }
            | TacticalAction::Signature { unit_id, target } => {
                let is_sig = matches!(action, TacticalAction::Signature { .. });
                let Some(attacker) = self.unit_by_id(*unit_id) else {
                    return invalid_preview("Unit not found");
                };
                if attacker.acted {
                    return invalid_preview("Unit already acted");
                }
                if is_sig && matches!(attacker.class, UnitClass::Cruiser | UnitClass::Infantry) {
                    return ActionPreview {
                        valid: true,
                        summary: format!("{}: +2 Shield", attacker.class.signature_name()),
                        base_damage: 0,
                        flank_bonus: 0,
                        elevation_or_orbit_bonus: 0,
                        cover_reduction: 0,
                        collision_damage: 0,
                        total_damage: 0,
                        push_to: None,
                        blocked_by_shield: false,
                        will_destroy: false,
                    };
                }

                // Allow ground units to directly attack an enemy Shield Generator structure!
                let targeting_shield_gen = self.mode == BattleMode::Ground
                    && self
                        .shield_domes
                        .iter()
                        .any(|d| d.hp > 0 && d.pos == *target)
                    && self.unit_at(*target).is_none();

                let dist = attacker.pos.distance(*target, self.mode);
                if dist < attacker.min_range || dist > attacker.max_range {
                    return invalid_preview("Target out of range");
                }

                if targeting_shield_gen {
                    let dmg = attacker.attack + if attacker.overclocked { 2 } else { 0 };
                    return ActionPreview {
                        valid: true,
                        summary: format!("Strike Shield Generator: {} dmg", dmg),
                        base_damage: dmg,
                        flank_bonus: 0,
                        elevation_or_orbit_bonus: 0,
                        cover_reduction: 0,
                        collision_damage: 0,
                        total_damage: dmg,
                        push_to: None,
                        blocked_by_shield: false,
                        will_destroy: false,
                    };
                }

                let Some(defender) = self.unit_at(*target) else {
                    return invalid_preview("No target on tile");
                };
                if defender.team == attacker.team {
                    return invalid_preview("Cannot target allied unit");
                }

                let mut base = attacker.attack;
                if attacker.overclocked {
                    base += 2;
                }

                // Elevation (Ground) or Higher-Orbit Gravity Well Advantage (Space)
                let elev_diff = self.elevation_at(attacker.pos) - self.elevation_at(defender.pos);
                let elevation_or_orbit_bonus = match self.mode {
                    BattleMode::Space => {
                        if elev_diff > 0 { 1 } else { 0 } // Higher orbit firing down gravity well: +1 dmg
                    }
                    BattleMode::Ground => {
                        if elev_diff > 0 {
                            1
                        } else if elev_diff < 0 {
                            -1 // Uphill penalty favors defenders!
                        } else {
                            0
                        }
                    }
                };

                let flank = if self.is_flanked(attacker, defender) { 1 } else { 0 };
                let ignore_cover = is_sig
                    && matches!(attacker.class, UnitClass::SiegeArtillery | UnitClass::Specialist);
                let lunar_cover = if self.mode == BattleMode::Space
                    && self
                        .body_at(defender.pos)
                        .map(|b| b.moons >= 1)
                        .unwrap_or(false)
                {
                    1
                } else {
                    0
                };
                let cover = if ignore_cover {
                    0
                } else {
                    self.terrain_at(defender.pos).cover_value() + lunar_cover
                };
                let (atk_doc, def_doc) = match attacker.team {
                    Team::Attacker => (&self.attacker_doctrine, &self.defender_doctrine),
                    Team::Defender => (&self.defender_doctrine, &self.attacker_doctrine),
                };
                let (doctrine_mod, doctrine_note) = if self.mode == BattleMode::Space
                    || atk_doc.is_post_ascension() != def_doc.is_post_ascension()
                {
                    atk_doc.matchup_modifier(def_doc, defender.class)
                } else {
                    (0, None)
                };

                let direct_dmg = (base + flank + elevation_or_orbit_bonus + doctrine_mod - cover).max(1);

                let pushes = is_sig
                    && matches!(
                        attacker.class,
                        UnitClass::Corvette
                            | UnitClass::Artillery
                            | UnitClass::Armor
                            | UnitClass::Dreadnought
                            | UnitClass::GSV
                    );
                let (push_to, collided) = if pushes {
                    self.push_destination(attacker.pos, defender.pos)
                } else {
                    (None, false)
                };
                let collision_damage = if collided { 2 } else { 0 };
                let total_damage = direct_dmg + collision_damage;
                let will_destroy = total_damage >= defender.hp + defender.shield;

                let mut notes = vec![format!("{} dmg", total_damage)];
                if elevation_or_orbit_bonus > 0 {
                    notes.push(if self.mode == BattleMode::Space {
                        "High Orbit +1".into()
                    } else {
                        "High Ground +1".into()
                    });
                } else if elevation_or_orbit_bonus < 0 {
                    notes.push("Uphill -1".into());
                }
                if flank > 0 {
                    notes.push("Flank +1".into());
                }
                if cover > 0 {
                    notes.push(format!("Fortified -{}", cover));
                }
                if let Some(dnote) = doctrine_note {
                    notes.push(dnote.into());
                }
                if collided {
                    notes.push("Collision +2!".into());
                } else if push_to.is_some() {
                    notes.push("Push".into());
                }
                if will_destroy {
                    notes.push("DESTROY".into());
                }

                ActionPreview {
                    valid: true,
                    summary: notes.join(" · "),
                    base_damage: base,
                    flank_bonus: flank,
                    elevation_or_orbit_bonus,
                    cover_reduction: cover,
                    collision_damage,
                    total_damage,
                    push_to,
                    blocked_by_shield: false,
                    will_destroy,
                }
            }
            TacticalAction::Brace { .. } => ActionPreview {
                valid: true,
                summary: "Brace: +2 Shield until next turn".into(),
                base_damage: 0,
                flank_bonus: 0,
                elevation_or_orbit_bonus: 0,
                cover_reduction: 0,
                collision_damage: 0,
                total_damage: 0,
                push_to: None,
                blocked_by_shield: false,
                will_destroy: false,
            },
            _ => invalid_preview("Select an action"),
        }
    }

    pub fn apply_action(&mut self, action: TacticalAction) -> Result<(), TacticalError> {
        if self.outcome.is_some() {
            return Err(TacticalError::BattleFinished);
        }

        match action {
            TacticalAction::Move { unit_id, to } => {
                let reachable = self.reachable_tiles(unit_id);
                let found = reachable
                    .iter()
                    .find(|r| r.pos == to)
                    .copied()
                    .ok_or(TacticalError::InvalidTarget(to.x, to.y))?;

                let mode = self.mode;
                let unit = self
                    .units
                    .iter_mut()
                    .find(|u| u.hp > 0 && u.id == unit_id)
                    .ok_or(TacticalError::UnitNotFound(unit_id))?;
                if unit.team != self.active_team {
                    return Err(TacticalError::WrongTurn);
                }
                if unit.moved {
                    return Err(TacticalError::AlreadyMoved);
                }
                if mode == BattleMode::Space {
                    if unit.delta_v < found.cost {
                        return Err(TacticalError::InsufficientDeltaV(found.cost, unit.delta_v));
                    }
                    unit.delta_v -= found.cost;
                }
                unit.pos = to;
                unit.moved = true;
                let msg = if mode == BattleMode::Space {
                    format!(
                        "{:?} {:?} burned {} Δv to Orbit Ring {} Sector {}.",
                        unit.team, unit.class, found.cost, to.y, to.x
                    )
                } else {
                    format!("{:?} {:?} advanced to ({}, {}).", unit.team, unit.class, to.x, to.y)
                };
                self.log.push(msg);
            }
            TacticalAction::OrbitalBombard { target } => {
                if self.active_team != Team::Attacker {
                    return Err(TacticalError::WrongTurn);
                }
                let preview = self.preview_action(&TacticalAction::OrbitalBombard { target });
                if !preview.valid {
                    return Err(TacticalError::AbilityUnavailable);
                }
                self.orbital_bombardments_left -= 1;
                self.orbital_bombardment_used_this_turn = true;
                if preview.blocked_by_shield {
                    self.log.push(format!(
                        "Orbital Bombardment on ({}, {}) DEFLECTED by Planetary Shield Dome!",
                        target.x, target.y
                    ));
                } else {
                    if let Some(u) = self.units.iter_mut().find(|u| u.hp > 0 && u.pos == target) {
                        // Orbital Bombardment pierces tactical shields and hits hull/garrison directly
                        u.shield = 0;
                        u.hp = (u.hp - preview.total_damage).max(0);
                    }
                    let tile = self.grid[target.y as usize][target.x as usize];
                    let dev = match tile {
                        Terrain::City => 25.0,
                        Terrain::MilitaryBase => 15.0,
                        Terrain::Strongpoint => 10.0,
                        _ => 4.0,
                    };
                    self.planet_devastation = (self.planet_devastation + dev).min(100.0);

                    if tile == Terrain::Strongpoint {
                        self.grid[target.y as usize][target.x as usize] = Terrain::Plains;
                        self.log.push(format!(
                            "Orbital Bombardment shattered Strongpoint at ({}, {}) for {} dmg (+{}% Devastation)!",
                            target.x, target.y, preview.total_damage, dev as u32
                        ));
                    } else if tile == Terrain::City {
                        self.log.push(format!(
                            "Orbital Bombardment devastated City at ({}, {}) for {} dmg (+{}% Devastation — economy crippled)!",
                            target.x, target.y, preview.total_damage, dev as u32
                        ));
                    } else {
                        self.log.push(format!(
                            "Orbital Bombardment struck ({}, {}) for {} dmg (+{}% Devastation).",
                            target.x, target.y, preview.total_damage, dev as u32
                        ));
                    }
                }
            }
            TacticalAction::Attack { unit_id, target } => {
                self.resolve_offensive(unit_id, target, false)?;
            }
            TacticalAction::Signature { unit_id, target } => {
                let (team, class, pos, acted) = {
                    let u = self
                        .unit_by_id(unit_id)
                        .ok_or(TacticalError::UnitNotFound(unit_id))?;
                    (u.team, u.class, u.pos, u.acted)
                };
                if team != self.active_team {
                    return Err(TacticalError::WrongTurn);
                }
                if acted {
                    return Err(TacticalError::AlreadyActed);
                }
                match class {
                    UnitClass::Cruiser | UnitClass::Infantry => {
                        let mode = self.mode;
                        for u in &mut self.units {
                            if u.hp > 0 && u.team == team && u.pos.distance(pos, mode) <= 1 {
                                u.shield = (u.shield + 2).min(4);
                            }
                        }
                        if let Some(u) = self.units.iter_mut().find(|u| u.id == unit_id) {
                            u.acted = true;
                        }
                        self.log.push(format!(
                            "{:?} {:?} activated {}!",
                            team,
                            class,
                            class.signature_name()
                        ));
                    }
                    _ => {
                        self.resolve_offensive(unit_id, target, true)?;
                    }
                }
            }
            TacticalAction::Ascension { unit_id, target } => {
                let power = match self.active_team {
                    Team::Attacker => {
                        if self.attacker_ascension_used {
                            return Err(TacticalError::AbilityUnavailable);
                        }
                        self.attacker_ascension
                    }
                    Team::Defender => {
                        if self.defender_ascension_used {
                            return Err(TacticalError::AbilityUnavailable);
                        }
                        self.defender_ascension
                    }
                };
                if power == AscensionPower::None {
                    return Err(TacticalError::AbilityUnavailable);
                }
                let unit_pos = self
                    .unit_by_id(unit_id)
                    .ok_or(TacticalError::UnitNotFound(unit_id))?
                    .pos;
                match power {
                    AscensionPower::PsionicShift => {
                        let Some(target_unit) = self.unit_at(target) else {
                            return Err(TacticalError::InvalidTarget(target.x, target.y));
                        };
                        let target_id = target_unit.id;
                        let (push_to, collided) = self.push_destination(unit_pos, target);
                        if let Some(dest) = push_to {
                            if let Some(u) = self.units.iter_mut().find(|u| u.id == target_id) {
                                u.pos = dest;
                            }
                            self.log.push(format!("Psionic Shift hurled unit #{}!", target_id));
                        } else if collided {
                            if let Some(u) = self.units.iter_mut().find(|u| u.id == target_id) {
                                apply_damage(u, 3);
                            }
                            self.log.push(format!("Psionic Shift slammed unit #{} for 3 dmg!", target_id));
                        }
                    }
                    AscensionPower::SyntheticBoost => {
                        if let Some(u) = self.units.iter_mut().find(|u| u.id == unit_id) {
                            u.overclocked = true;
                            u.delta_v = (u.delta_v + 2).min(u.max_delta_v);
                        }
                        self.log.push("Synthetic Overclock (+2 Atk, +2 Δv)!".into());
                    }
                    AscensionPower::BioRegen => {
                        let team = self.active_team;
                        let mode = self.mode;
                        for u in &mut self.units {
                            if u.hp > 0 && u.team == team && u.pos.distance(unit_pos, mode) <= 1 {
                                u.hp = (u.hp + 2).min(u.max_hp);
                            }
                        }
                        self.log.push("Bio-Mastery Regeneration (+2 HP aura)!".into());
                    }
                    AscensionPower::VoidAnchor => {
                        if let Some(u) = self.units.iter_mut().find(|u| u.id == unit_id) {
                            u.shield = (u.shield + 2).min(4);
                        }
                        if let Some(enemy) = self.units.iter_mut().find(|u| u.hp > 0 && u.pos == target) {
                            enemy.slowed = true;
                            enemy.delta_v = (enemy.delta_v - 2).max(0);
                        }
                        self.log.push("Void Anchor drained enemy Δv!".into());
                    }
                    AscensionPower::None => {}
                }
                match self.active_team {
                    Team::Attacker => self.attacker_ascension_used = true,
                    Team::Defender => self.defender_ascension_used = true,
                }
            }
            TacticalAction::Brace { unit_id } => {
                let unit = self
                    .units
                    .iter_mut()
                    .find(|u| u.hp > 0 && u.id == unit_id)
                    .ok_or(TacticalError::UnitNotFound(unit_id))?;
                if unit.team != self.active_team {
                    return Err(TacticalError::WrongTurn);
                }
                if unit.acted {
                    return Err(TacticalError::AlreadyActed);
                }
                unit.shield = (unit.shield + 2).min(4);
                unit.acted = true;
                self.log.push(format!("{:?} {:?} braced (+2 Shield).", unit.team, unit.class));
            }
            TacticalAction::EndTurn => {
                self.advance_turn();
            }
        }

        self.check_victory();
        Ok(())
    }

    fn resolve_offensive(
        &mut self,
        unit_id: u32,
        target: Pos,
        is_signature: bool,
    ) -> Result<(), TacticalError> {
        let preview = self.preview_action(&if is_signature {
            TacticalAction::Signature { unit_id, target }
        } else {
            TacticalAction::Attack { unit_id, target }
        });
        if !preview.valid {
            return Err(TacticalError::InvalidTarget(target.x, target.y));
        }

        let (atk_team, atk_class, atk_pos) = {
            let u = self
                .unit_by_id(unit_id)
                .ok_or(TacticalError::UnitNotFound(unit_id))?;
            if u.team != self.active_team {
                return Err(TacticalError::WrongTurn);
            }
            (u.team, u.class, u.pos)
        };

        if let Some(u) = self.units.iter_mut().find(|u| u.id == unit_id) {
            u.acted = true;
            u.overclocked = false;
        }

        // Check if attacking a Shield Generator directly
        if self.mode == BattleMode::Ground && self.unit_at(target).is_none() {
            if let Some(dome) = self
                .shield_domes
                .iter_mut()
                .find(|d| d.hp > 0 && d.pos == target)
            {
                dome.hp = (dome.hp - preview.total_damage).max(0);
                if dome.hp == 0 {
                    self.grid[target.y as usize][target.x as usize] = Terrain::Plains;
                    self.log.push(
                        "Planetary Shield Generator DESTROYED! Orbital Bombardment dome collapsed!"
                            .into(),
                    );
                } else {
                    self.log.push(format!(
                        "Shield Generator damaged ({}/{} HP remaining).",
                        dome.hp, dome.max_hp
                    ));
                }
                return Ok(());
            }
        }

        let target_id = self
            .unit_at(target)
            .ok_or(TacticalError::InvalidTarget(target.x, target.y))?
            .id;
        let target_terrain = self.terrain_at(target);

        if let Some(def) = self.units.iter_mut().find(|u| u.id == target_id) {
            apply_damage(def, preview.total_damage);
            if let Some(dest) = preview.push_to {
                if def.hp > 0 {
                    def.pos = dest;
                }
            }
            if is_signature
                && matches!(atk_class, UnitClass::Carrier | UnitClass::Specialist)
                && def.hp > 0
            {
                def.slowed = true;
                def.delta_v = (def.delta_v - 2).max(0);
            }
            let status = if def.hp <= 0 { "DESTROYED!" } else { "damaged" };
            self.log.push(format!(
                "{:?} {:?} {} {:?} ({}).",
                atk_team, atk_class, status, def.class, preview.summary
            ));
        }

        // Nanotech weapon doctrine: self-replicating nanite hull-siphon (+1 HP on hit in space)
        let atk_doc = match atk_team {
            Team::Attacker => self.attacker_doctrine,
            Team::Defender => self.defender_doctrine,
        };
        if self.mode == BattleMode::Space && atk_doc.weapon == WeaponDoctrine::Nanotech {
            if let Some(u) = self.units.iter_mut().find(|u| u.id == unit_id && u.hp > 0) {
                u.hp = (u.hp + 1).min(u.max_hp);
            }
        }

        if is_signature && matches!(atk_class, UnitClass::Dreadnought | UnitClass::GSV) {
            // Flagship / GSV field-enclosure aura grants Shield to adjacent allies
            let bonus = if atk_class == UnitClass::GSV { 2 } else { 1 };
            let mode = self.mode;
            for ally in &mut self.units {
                if ally.hp > 0
                    && ally.team == atk_team
                    && ally.pos.distance(atk_pos, mode) <= 1
                {
                    ally.shield = (ally.shield + bonus).min(4);
                }
            }
            self.log.push(format!(
                "{:?} Command/Field Aura bolstered adjacent ships (+{} Shield)!",
                atk_class, bonus
            ));
        }

        // Urban/base collateral damage when fighting inside Cities or Military Bases
        if self.mode == BattleMode::Ground
            && matches!(target_terrain, Terrain::City | Terrain::MilitaryBase)
        {
            let dev = if atk_class == UnitClass::SiegeArtillery {
                14.0
            } else {
                5.0
            };
            self.planet_devastation = (self.planet_devastation + dev).min(100.0);
            self.log.push(format!(
                "Collateral damage to {:?} (+{}% Planetary Devastation).",
                target_terrain, dev as u32
            ));
        }

        // Strongpoint defensive counter-fire when attacked from adjacent tile
        if self.mode == BattleMode::Ground
            && target_terrain == Terrain::Strongpoint
            && atk_pos.distance(target, BattleMode::Ground) == 1
        {
            if let Some(atk) = self.units.iter_mut().find(|u| u.id == unit_id && u.hp > 0) {
                apply_damage(atk, 1);
                self.log.push("Strongpoint bunkers returned 1 counter-fire dmg!".into());
            }
        }

        Ok(())
    }

    fn advance_turn(&mut self) {
        let team = self.active_team;
        let held_objectives = self
            .units
            .iter()
            .filter(|u| u.hp > 0 && u.team == team && self.terrain_at(u.pos).is_objective())
            .count() as u32;
        if held_objectives > 0 {
            match team {
                Team::Attacker => self.attacker_vp += held_objectives,
                Team::Defender => self.defender_vp += held_objectives,
            }
            self.log.push(format!("{:?} scored +{} VP from objectives.", team, held_objectives));
        }

        // Military Base heals garrisoned unit; fortified Defenders regenerate +1 entrenchment shield
        if self.mode == BattleMode::Ground {
            for u in &mut self.units {
                if u.hp > 0 && u.team == team {
                    let t = self.grid[u.pos.y as usize][u.pos.x as usize];
                    if t == Terrain::MilitaryBase {
                        u.hp = (u.hp + 1).min(u.max_hp);
                    }
                    if team == Team::Defender
                        && matches!(t, Terrain::City | Terrain::MilitaryBase | Terrain::Strongpoint)
                    {
                        u.shield = (u.shield + 1).min(4);
                    }
                }
            }
        }

        if self.active_team == Team::Attacker {
            self.active_team = Team::Defender;
        } else {
            self.active_team = Team::Attacker;
            self.turn += 1;
            self.orbital_bombardment_used_this_turn = false;
            // Resolve telegraphed strikes (Solar Flares / Gridfire / Siege Mortars) before new telegraphs!
            self.resolve_telegraphed_strikes();
            // Apply natural orbital drift at the start of each full round in Space combat!
            if self.mode == BattleMode::Space {
                self.apply_orbital_drift();
                // Every even turn, the central star telegraphs a Solar Flare on 2 Low-Orbit sectors!
                if self.turn % 2 == 0 && self.turn <= self.max_turns {
                    let s1 = Pos::wrap_sector((self.turn as i32 * 3) % ORBIT_SECTORS);
                    let s2 = Pos::wrap_sector(s1 + 4);
                    self.telegraphed_strikes.push(TelegraphedStrike {
                        kind: TelegraphKind::SolarFlare,
                        target: Pos::new(s1, 0),
                        damage: 3,
                        source_team: None,
                    });
                    self.telegraphed_strikes.push(TelegraphedStrike {
                        kind: TelegraphKind::SolarFlare,
                        target: Pos::new(s2, 0),
                        damage: 3,
                        source_team: None,
                    });
                    self.log.push(format!(
                        "SOLAR FLARE WARNING: Low Orbit sectors {} & {} will erupt next round (3 dmg) — burn Δv or push enemies into them!",
                        s1, s2
                    ));
                }
            }
        }

        let next_team = self.active_team;
        for u in &mut self.units {
            if u.hp > 0 && u.team == next_team {
                u.moved = false;
                u.acted = false;
                u.slowed = false;
                u.shield = (u.shield - 1).max(0);
                if self.mode == BattleMode::Space {
                    u.delta_v = (u.delta_v + u.dv_regen).min(u.max_delta_v);
                }
            }
        }
    }

    fn resolve_telegraphed_strikes(&mut self) {
        if self.telegraphed_strikes.is_empty() {
            return;
        }
        let strikes = std::mem::take(&mut self.telegraphed_strikes);
        for st in strikes {
            if let Some(u) = self.units.iter_mut().find(|u| u.hp > 0 && u.pos == st.target) {
                apply_damage(u, st.damage);
                self.log.push(format!(
                    "{:?} struck {:?} at ({}, {}) for {} dmg!",
                    st.kind, u.class, st.target.x, st.target.y, st.damage
                ));
            }
        }
    }

    fn apply_orbital_drift(&mut self) {
        let unit_ids: Vec<u32> = self
            .units
            .iter()
            .filter(|u| u.hp > 0)
            .map(|u| u.id)
            .collect();
        for uid in unit_ids {
            let cur = self.units.iter().find(|u| u.id == uid).unwrap().pos;
            let drift = self.ring_drift(cur.y);
            if drift == 0 {
                continue;
            }
            let mut pos = cur;
            for _ in 0..drift {
                let next = Pos::new(Pos::wrap_sector(pos.x + 1), pos.y);
                let blocked = !self.terrain_at(next).is_passable()
                    || self.units.iter().any(|u| u.hp > 0 && u.id != uid && u.pos == next);
                if blocked {
                    break;
                }
                pos = next;
            }
            if let Some(u) = self.units.iter_mut().find(|u| u.id == uid) {
                u.pos = pos;
            }
        }
        // Planets and their moons revolve around the star using the system's custom ring drifts!
        if let Some(layout) = &mut self.system_layout {
            for body in &mut layout.bodies {
                let d = layout.ring_drifts.get(body.ring as usize).copied().unwrap_or(0);
                body.sector = Pos::wrap_sector(body.sector + d);
            }
        }
        self.log.push("Orbital mechanics: ships and planets revolved along their custom orbits.".into());
    }

    fn check_victory(&mut self) {
        if self.outcome.is_some() {
            return;
        }
        let atk_alive: Vec<UnitClass> = self
            .units
            .iter()
            .filter(|u| u.hp > 0 && u.team == Team::Attacker)
            .map(|u| u.class)
            .collect();
        let def_alive: Vec<UnitClass> = self
            .units
            .iter()
            .filter(|u| u.hp > 0 && u.team == Team::Defender)
            .map(|u| u.class)
            .collect();

        let finished = if atk_alive.is_empty() {
            Some((Team::Defender, "Attacker force eliminated".to_string()))
        } else if def_alive.is_empty() {
            Some((Team::Attacker, "Defender force eliminated".to_string()))
        } else if self.turn > self.max_turns {
            let atk_hp: i32 = self
                .units
                .iter()
                .filter(|u| u.hp > 0 && u.team == Team::Attacker)
                .map(|u| u.hp)
                .sum();
            let def_hp: i32 = self
                .units
                .iter()
                .filter(|u| u.hp > 0 && u.team == Team::Defender)
                .map(|u| u.hp)
                .sum();
            // Ground combat ties favor the Defender!
            let winner = if self.attacker_vp != self.defender_vp {
                if self.attacker_vp > self.defender_vp {
                    Team::Attacker
                } else {
                    Team::Defender
                }
            } else if atk_hp > def_hp {
                Team::Attacker
            } else {
                Team::Defender
            };
            Some((
                winner,
                format!(
                    "Turn limit reached (VP {}–{}, HP {}–{})",
                    self.attacker_vp, self.defender_vp, atk_hp, def_hp
                ),
            ))
        } else {
            None
        };

        if let Some((winner, reason)) = finished {
            let (winner_empire_id, loser_empire_id) = match winner {
                Team::Attacker => (self.attacker_empire_id, self.defender_empire_id),
                Team::Defender => (self.defender_empire_id, self.attacker_empire_id),
            };
            self.log.push(format!("Battle ended: {:?} victory ({})!", winner, reason));
            self.outcome = Some(BattleOutcome {
                winner,
                winner_empire_id,
                loser_empire_id,
                attacker_survivors: atk_alive,
                defender_survivors: def_alive,
                attacker_vp: self.attacker_vp,
                defender_vp: self.defender_vp,
                turns_played: self.turn.min(self.max_turns),
                planet_devastation: self.planet_devastation,
                reason,
            });
        }
    }

    pub fn run_ai_turn(&mut self, doctrine: StandingDoctrine) {
        if self.outcome.is_some() {
            return;
        }
        let team = self.active_team;
        let unit_ids: Vec<u32> = self
            .units
            .iter()
            .filter(|u| u.hp > 0 && u.team == team)
            .map(|u| u.id)
            .collect();

        for uid in unit_ids {
            if self.outcome.is_some() {
                break;
            }
            let reachable = self.reachable_tiles(uid);
            if !reachable.is_empty() {
                if let Some(best_tile) = self.pick_ai_move(uid, &reachable, doctrine) {
                    let _ = self.apply_action(TacticalAction::Move {
                        unit_id: uid,
                        to: best_tile,
                    });
                }
            }
            if self.outcome.is_some() {
                break;
            }
            let enemies: Vec<Pos> = self
                .units
                .iter()
                .filter(|u| u.hp > 0 && u.team != team)
                .map(|u| u.pos)
                .collect();

            let mut best_action: Option<(i32, TacticalAction)> = None;
            for enemy_pos in enemies {
                for is_sig in [true, false] {
                    let action = if is_sig {
                        TacticalAction::Signature {
                            unit_id: uid,
                            target: enemy_pos,
                        }
                    } else {
                        TacticalAction::Attack {
                            unit_id: uid,
                            target: enemy_pos,
                        }
                    };
                    let preview = self.preview_action(&action);
                    if preview.valid && preview.total_damage > 0 {
                        let score = preview.total_damage * 10
                            + if preview.will_destroy { 40 } else { 0 }
                            + preview.collision_damage * 8;
                        if best_action.as_ref().map(|(s, _)| score > *s).unwrap_or(true) {
                            best_action = Some((score, action));
                        }
                    }
                }
            }

            if let Some((_, act)) = best_action {
                let _ = self.apply_action(act);
            } else {
                let _ = self.apply_action(TacticalAction::Brace { unit_id: uid });
            }
        }

        if self.outcome.is_none() {
            let _ = self.apply_action(TacticalAction::EndTurn);
        }
    }

    fn pick_ai_move(
        &self,
        unit_id: u32,
        reachable: &[ReachableTile],
        doctrine: StandingDoctrine,
    ) -> Option<Pos> {
        let unit = self.unit_by_id(unit_id)?;
        let enemies: Vec<Pos> = self
            .units
            .iter()
            .filter(|u| u.hp > 0 && u.team != unit.team)
            .map(|u| u.pos)
            .collect();
        if enemies.is_empty() {
            return None;
        }

        // Consider staying put (especially crucial for entrenched Ground Defenders in Cities/Strongpoints!)
        let mut best: Option<(i32, Pos)> = None;
        let mut candidates: Vec<(Pos, i32)> = reachable.iter().map(|r| (r.pos, r.cost)).collect();
        candidates.push((unit.pos, 0));

        for (pos, move_cost) in candidates {
            let mut score = 0i32;
            let terrain = self.terrain_at(pos);
            if terrain.is_objective() {
                score += if self.mode == BattleMode::Ground && unit.team == Team::Defender {
                    55
                } else {
                    28
                };
            }
            score += terrain.cover_value()
                * if self.mode == BattleMode::Ground && unit.team == Team::Defender {
                    22
                } else {
                    10
                };
            score += self.elevation_at(pos) * 8;
            if self.mode == BattleMode::Space {
                score -= move_cost * 3; // Conserve Δv
            }

            let min_enemy_dist = enemies
                .iter()
                .map(|e| pos.distance(*e, self.mode))
                .min()
                .unwrap_or(10);

            let desired = match doctrine {
                StandingDoctrine::Defensive => 2,
                StandingDoctrine::Aggressive => 1,
                StandingDoctrine::HitAndRun => 2,
            };
            score -= (min_enemy_dist - desired).abs() * 5;
            if min_enemy_dist >= unit.min_range && min_enemy_dist <= unit.max_range {
                score += 18;
            }

            if best.map(|(s, _)| score > s).unwrap_or(true) {
                best = Some((score, pos));
            }
        }
        best.and_then(|(_, p)| if p == unit.pos { None } else { Some(p) })
    }

    pub fn auto_resolve(
        &mut self,
        attacker_doctrine: StandingDoctrine,
        defender_doctrine: StandingDoctrine,
    ) -> BattleOutcome {
        let mut guard = 0;
        while self.outcome.is_none() && guard < 40 {
            let doc = match self.active_team {
                Team::Attacker => attacker_doctrine,
                Team::Defender => defender_doctrine,
            };
            self.run_ai_turn(doc);
            guard += 1;
        }
        self.outcome.clone().expect("auto_resolve must produce outcome")
    }
}

fn apply_damage(unit: &mut TacticalUnit, amount: i32) {
    let absorbed = unit.shield.min(amount);
    unit.shield -= absorbed;
    unit.hp = (unit.hp - (amount - absorbed)).max(0);
}

fn invalid_preview(reason: &str) -> ActionPreview {
    ActionPreview {
        valid: false,
        summary: reason.into(),
        base_damage: 0,
        flank_bonus: 0,
        elevation_or_orbit_bonus: 0,
        cover_reduction: 0,
        collision_damage: 0,
        total_damage: 0,
        push_to: None,
        blocked_by_shield: false,
        will_destroy: false,
    }
}

fn find_open_spawn(grid: &[Vec<Terrain>], preferred: Pos, mode: BattleMode, num_rings: i32) -> Pos {
    if grid[preferred.y as usize][preferred.x as usize].is_passable() {
        return preferred;
    }
    for n in preferred.neighbors(mode, num_rings) {
        if grid[n.y as usize][n.x as usize].is_passable() {
            return n;
        }
    }
    preferred
}

fn generate_map(
    mode: BattleMode,
    seed: u64,
    num_rings: i32,
) -> (Vec<Vec<Terrain>>, Vec<Vec<i32>>, Vec<ShieldDome>) {
    match mode {
        BattleMode::Space => {
            let rings = num_rings.max(3) as usize;
            let mut grid = vec![vec![Terrain::Open; ORBIT_SECTORS as usize]; rings];
            let mut elevation = vec![vec![0; ORBIT_SECTORS as usize]; rings];
            for r in 0..rings {
                for s in 0..ORBIT_SECTORS as usize {
                    elevation[r][s] = r as i32; // Outer ring = higher orbital gravity potential
                }
            }
            // Key Orbital Stations in Mid Orbit (ring 1) opposite each other
            grid[1][2] = Terrain::Station;
            grid[1][6] = Terrain::Station;

            // Asteroids, Nebulae, and Gravity Wells
            let offset = (seed % 2) as usize;
            grid[0][(1 + offset) % 8] = Terrain::Asteroid;
            grid[0][(5 + offset) % 8] = Terrain::Asteroid;
            grid[1][(0 + offset) % 8] = Terrain::Nebula;
            grid[1][(4 + offset) % 8] = Terrain::Nebula;
            grid[rings - 1][(2 + offset) % 8] = Terrain::Asteroid;
            grid[rings - 1][(6 + offset) % 8] = Terrain::GravityWell;
            (grid, elevation, vec![])
        }
        BattleMode::Ground => {
            // 7x7 Topographic planetary surface with Cities, Military Bases, Strongpoints & Shield Generator
            let mut grid = vec![vec![Terrain::Plains; GRID_SIZE as usize]; GRID_SIZE as usize];
            let mut elevation = vec![vec![0; GRID_SIZE as usize]; GRID_SIZE as usize];

            // Create a natural ridge spine running down columns 3..5 (favoring defender!)
            for y in 0..7 {
                elevation[y][3] = 1;
                elevation[y][4] = 1;
                elevation[y][5] = 1;
            }
            elevation[1][3] = 2;
            elevation[5][3] = 2;
            grid[1][3] = Terrain::Mountain;
            grid[5][3] = Terrain::Mountain;

            // Ridges on flanking hills
            grid[2][3] = Terrain::Ridge;
            grid[4][3] = Terrain::Ridge;

            // Defensive Strongpoints guarding the approaches
            grid[2][4] = Terrain::Strongpoint;
            grid[4][4] = Terrain::Strongpoint;

            // Cities & Military Base in the defender's heartland
            grid[3][5] = Terrain::City;
            grid[1][5] = Terrain::MilitaryBase;
            grid[5][5] = Terrain::City;

            // Planetary Shield Generator protecting the central fortifications from Orbital Bombardment!
            let shield_pos = Pos::new(4, 3);
            grid[shield_pos.y as usize][shield_pos.x as usize] = Terrain::ShieldGenerator;
            let shield_domes = vec![ShieldDome {
                pos: shield_pos,
                hp: 6,
                max_hp: 6,
                radius: 2,
            }];

            let _ = seed;
            (grid, elevation, shield_domes)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_space_blueprints() -> (FleetBlueprint, FleetBlueprint) {
        (
            FleetBlueprint {
                empire_id: 1,
                units: vec![UnitClass::Corvette, UnitClass::Cruiser, UnitClass::Artillery],
                tech_attack_bonus: 0,
                tech_hp_bonus: 0,
                ascension: AscensionPower::PsionicShift,
                doctrine: StandingDoctrine::Aggressive,
                military: MilitaryDoctrine::default(),
            },
            FleetBlueprint {
                empire_id: 2,
                units: vec![UnitClass::Corvette, UnitClass::Cruiser],
                tech_attack_bonus: 0,
                tech_hp_bonus: 0,
                ascension: AscensionPower::None,
                doctrine: StandingDoctrine::Defensive,
                military: MilitaryDoctrine::default(),
            },
        )
    }

    #[test]
    fn test_space_orbital_drift_and_delta_v() {
        let (atk, def) = sample_space_blueprints();
        let mut state = TacticalState::new(1, 1, None, "Helios".into(), BattleMode::Space, 42, None, &atk, &def);
        // Place Corvette in Low Orbit (ring 0, sector 2) with clear orbital path
        state.grid[0][3] = Terrain::Open;
        state.grid[0][4] = Terrain::Open;
        state.grid[0][5] = Terrain::Open;
        state.grid[0][6] = Terrain::Open;
        state.units[0].pos = Pos::new(2, 0);
        let initial_dv = state.units[0].delta_v;
        // Burn prograde along same ring (1 Δv)
        state
            .apply_action(TacticalAction::Move {
                unit_id: state.units[0].id,
                to: Pos::new(3, 0),
            })
            .unwrap();
        assert_eq!(state.units[0].delta_v, initial_dv - 1);

        let drift = state.ring_drift(0);
        // End both turns to trigger custom orbital drift
        state.apply_action(TacticalAction::EndTurn).unwrap();
        state.apply_action(TacticalAction::EndTurn).unwrap();
        assert_eq!(state.units[0].pos.x, Pos::wrap_sector(3 + drift));
    }

    #[test]
    fn test_ground_orbital_bombardment_blocked_by_shield_dome() {
        let atk = FleetBlueprint {
            empire_id: 1,
            units: vec![UnitClass::Infantry, UnitClass::Armor, UnitClass::SiegeArtillery],
            tech_attack_bonus: 0,
            tech_hp_bonus: 0,
            ascension: AscensionPower::None,
            doctrine: StandingDoctrine::Aggressive,
            military: MilitaryDoctrine::default(),
        };
        let def = FleetBlueprint {
            empire_id: 2,
            units: vec![UnitClass::Infantry, UnitClass::Armor],
            tech_attack_bonus: 0,
            tech_hp_bonus: 0,
            ascension: AscensionPower::None,
            doctrine: StandingDoctrine::Defensive,
            military: MilitaryDoctrine::default(),
        };
        let mut state = TacticalState::new(2, 10, Some(4), "Vaelor Hold".into(), BattleMode::Ground, 7, None, &atk, &def);
        // Tile (5, 3) is inside radius-2 of ShieldGenerator at (4, 3)
        let preview = state.preview_action(&TacticalAction::OrbitalBombard {
            target: Pos::new(5, 3),
        });
        assert!(preview.valid);
        assert!(preview.blocked_by_shield);
        assert_eq!(preview.total_damage, 0);

        // Unshielded tile (1, 1) takes full 6 orbital bombardment damage
        let open_preview = state.preview_action(&TacticalAction::OrbitalBombard {
            target: Pos::new(1, 1),
        });
        assert!(!open_preview.blocked_by_shield);
        assert_eq!(open_preview.total_damage, 6);

        let outcome = state.auto_resolve(StandingDoctrine::Aggressive, StandingDoctrine::Defensive);
        assert!(outcome.turns_played <= MAX_TURNS);
    }
}
