export interface Resources {
  energy: number;
  minerals: number;
  organics: number;
  alloys: number;
  research: number;
  unity: number;
  exotics: number;
}

export type DistrictType =
  | 'Generator'
  | 'Mining'
  | 'Agriculture'
  | 'Foundry'
  | 'ResearchSpire'
  | 'Habitation';

export type GovernorPolicy =
  | 'Manual'
  | 'Balanced'
  | 'ForgeWorld'
  | 'ResearchSpire'
  | 'Extraction';

export type AscensionPath = 'None' | 'Psionic' | 'Synthetic' | 'BioMastery' | 'Voidborn';
export type UnitClass =
  | 'Corvette'
  | 'Cruiser'
  | 'Artillery'
  | 'Carrier'
  | 'Dreadnought'
  | 'GSV'
  | 'Infantry'
  | 'Armor'
  | 'SiegeArtillery'
  | 'Specialist';

export type MindTrait = 'Eccentric' | 'BenevolentHub' | 'QuietlyBelligerent';
export type AntagonistDoctrine =
  | 'Balanced'
  | 'IdiranCrusader'
  | 'AffrontBully'
  | 'AzadStratocracy'
  | 'FallenKeeper';
export type StarbaseLevel = 'None' | 'Outpost' | 'Starport' | 'CitadelBastion';
export type FleetOrder = 'Idle' | 'GuardChokepoint' | 'Blockade' | 'Patrol';
export type SpecialCircumstancesOp = 'SabotageShields' | 'SophonDisruption' | 'CulturalHegemony';

export interface PendingCovertOp {
  id: number;
  target_empire_id: number;
  op: SpecialCircumstancesOp;
  ticks_remaining: number;
}

export interface TelegraphedStrike {
  kind: 'SolarFlare' | 'Gridfire' | 'SiegeMortar';
  target: Pos;
  damage: number;
}
export type StandingDoctrine = 'Aggressive' | 'Defensive' | 'HitAndRun';
export type WarGoal = 'ClaimSystems' | 'Subjugate' | 'Humiliate';
export type PeaceKind = 'StatusQuo' | 'EnforceDemands' | 'Surrender';

export type InvasionDoctrine = 'CombinedArms' | 'SiegeBreaker' | 'SurgicalStrike';

export interface ShipBuildOrder {
  class: UnitClass;
  ticks_remaining: number;
  total_ticks: number;
}

export interface Planet {
  id: number;
  system_id: number;
  name: string;
  owner_id: number | null;
  traits: string[];
  max_districts: number;
  districts: Partial<Record<DistrictType, number>>;
  governor: GovernorPolicy;
  build_queue: DistrictType[];
  build_progress: number;
  ship_queue: ShipBuildOrder[];
  devastation: number;
  population: number;
  stability: number;
  supply_connected: boolean;
  is_orbital: boolean;
  mind_name: string | null;
  mind_trait: MindTrait | null;
  shields_sabotaged: boolean;
}

export type StarClass = 'RedDwarf' | 'YellowMainSequence' | 'BlueGiant' | 'NeutronStar';
export type BodyKind = 'Terrestrial' | 'GasGiant' | 'IceWorld' | 'Barren';

export interface OrbitalBody {
  name: string;
  kind: BodyKind;
  ring: number;
  sector: number;
  moons: number;
  color: string;
}

export interface SystemLayout {
  star_class: StarClass;
  num_rings: number;
  ring_drifts: number[];
  bodies: OrbitalBody[];
}

export type ZoneOfThought = 'SlowCore' | 'MiddleBeyond' | 'OuterBeyond';

export interface StoryChoice {
  id: string;
  label: string;
  flavor: string;
  effect_summary: string;
  chronicle_prose: string;
}

export interface StoryChapter {
  id: string;
  act: number;
  chapter_num: number;
  title: string;
  epigraph: string;
  body: string;
  portrait: string;
  speaker: string;
  choices: StoryChoice[];
  resolved: boolean;
}

export interface ChronicleEntry {
  tick: number;
  act: number;
  heading: string;
  prose: string;
}

export interface StarSystem {
  id: number;
  name: string;
  x: number;
  y: number;
  owner_id: number | null;
  hyperlanes: number[];
  planet_ids: number[];
  has_exotics: boolean;
  hidden_until_precursor: boolean;
  zone: ZoneOfThought;
  starbase: StarbaseLevel;
  layout: SystemLayout;
}

export interface Fleet {
  id: number;
  name: string;
  owner_id: number;
  system_id: number;
  path: number[];
  travel_progress: number;
  units: UnitClass[];
  doctrine: StandingDoctrine;
  order: FleetOrder;
  locked_battle_id: number | null;
}

export interface Leader {
  id: number;
  name: string;
  role: 'Director' | 'ChiefScientist' | 'HighAdmiral';
  portrait: string;
  level: number;
  xp: number;
  trait_name: string;
  trait_desc: string;
}

export type EdictKind =
  | 'FoundryOverdrive'
  | 'ResearchGrants'
  | 'SurveyThrusters'
  | 'EmergencyReconstruction'
  | 'PrecursorTriumph';

export interface ActiveBoost {
  kind: EdictKind;
  ticks_remaining: number;
}

export interface AnomalyChoice {
  id: string;
  label: string;
  reward_summary: string;
  grants_precursor_clue: boolean;
}

export interface AnomalyEvent {
  id: number;
  system_id: number;
  system_name: string;
  title: string;
  description: string;
  portrait: string;
  choices: AnomalyChoice[];
  resolved: boolean;
}

export interface Quest {
  id: string;
  title: string;
  description: string;
  progress: number;
  target: number;
  reward_summary: string;
  completed: boolean;
  claimed: boolean;
}

export type FleetStructure = 'SwarmCarriers' | 'LineCruisers' | 'CapitalTitans';
export type WeaponDoctrine = 'Energy' | 'Missiles' | 'Nanotech' | 'Antimatter';
export type DefenseDoctrine = 'Shields' | 'ReactiveArmor' | 'PointDefense' | 'PhaseCloak';

export interface Empire {
  id: number;
  name: string;
  color: string;
  is_ai: boolean;
  archetype: 'Standard' | 'StagnantAscendancy' | 'AwakenedEmpire';
  doctrine: AntagonistDoctrine;
  research_disrupted_ticks: number;
  resources: Resources;
  net_income: Resources;
  unlocked_techs: string[];
  active_astro: string | null;
  progress_astro: number;
  active_ind: string | null;
  progress_ind: number;
  active_soc: string | null;
  progress_soc: number;
  empire_size: number;
  admin_cap: number;
  sprawl_penalty_pct: number;
  ascension: AscensionPath;
  ascension_tier: number;
  fleet_structure: FleetStructure;
  weapon_doctrine: WeaponDoctrine;
  defense_doctrine: DefenseDoctrine;
  doctrine_locked: boolean;
  doctrine_refit_ticks: number;
  explored_systems: number[];
  surveyed_systems: number[];
  discovered_empires: number[];
  portrait: string;
  leaders: Leader[];
  active_boosts: ActiveBoost[];
  anomalies: AnomalyEvent[];
  quests: Quest[];
  precursor_relic_unlocked: boolean;
  story_chapters: StoryChapter[];
  chronicle: ChronicleEntry[];
  story_flags: string[];
  pending_ops: PendingCovertOp[];
}

export type RelationState =
  | 'Neutral'
  | 'Allied'
  | {
      AtWar: {
        initiator_id: number;
        goal: WarGoal;
        exhaustion_a: number;
        exhaustion_b: number;
      };
    }
  | {
      Vassal: {
        overlord_id: number;
        vassal_id: number;
        tribute_rate: number;
        loyalty: number;
      };
    };

export interface DiplomaticRelation {
  empire_a: number;
  empire_b: number;
  opinion: number;
  state: RelationState;
}

export interface Pos {
  x: number;
  y: number;
}

export interface ReachableTile {
  pos: Pos;
  cost: number;
}

export type Terrain =
  | 'Open'
  | 'Asteroid'
  | 'Nebula'
  | 'GravityWell'
  | 'Station'
  | 'Plains'
  | 'Ridge'
  | 'Mountain'
  | 'City'
  | 'MilitaryBase'
  | 'Strongpoint'
  | 'ShieldGenerator';

export interface ShieldDome {
  pos: Pos;
  hp: number;
  max_hp: number;
  radius: number;
}

export interface TacticalUnit {
  id: number;
  team: 'Attacker' | 'Defender';
  empire_id: number;
  class: UnitClass;
  pos: Pos;
  hp: number;
  max_hp: number;
  shield: number;
  attack: number;
  move_range: number;
  delta_v: number;
  max_delta_v: number;
  dv_regen: number;
  min_range: number;
  max_range: number;
  moved: boolean;
  acted: boolean;
  slowed: boolean;
  overclocked: boolean;
}

export interface TacticalState {
  id: number;
  system_id: number;
  planet_id: number | null;
  system_name: string;
  mode: 'Space' | 'Ground';
  turn: number;
  max_turns: number;
  active_team: 'Attacker' | 'Defender';
  attacker_empire_id: number;
  defender_empire_id: number;
  attacker_ascension: string;
  defender_ascension: string;
  attacker_ascension_used: boolean;
  defender_ascension_used: boolean;
  orbital_bombardments_left: number;
  orbital_bombardment_used_this_turn: boolean;
  shield_domes: ShieldDome[];
  telegraphed_strikes: TelegraphedStrike[];
  system_layout: SystemLayout | null;
  planet_devastation: number;
  attacker_vp: number;
  defender_vp: number;
  grid: Terrain[][];
  elevation: number[][];
  units: TacticalUnit[];
  log: string[];
}

export interface ActionPreview {
  valid: boolean;
  summary: string;
  base_damage: number;
  flank_bonus: number;
  elevation_or_orbit_bonus: number;
  cover_reduction: number;
  collision_damage: number;
  total_damage: number;
  push_to: Pos | null;
  blocked_by_shield: boolean;
  will_destroy: boolean;
}

export interface DigestEntry {
  tick: number;
  category: string;
  message: string;
}

export interface TechDef {
  id: string;
  name: string;
  domain: 'Astrophysics' | 'Industry' | 'Society';
  tier: number;
  cost: number;
  prereqs: string[];
  is_rare: boolean;
  summary: string;
}

export interface CrdtMetadata {
  tick: number;
  op_count: number;
  snapshot_bytes: number;
  last_delta_bytes: number;
}

export interface GalaxyState {
  tick: number;
  paused: boolean;
  speed: number;
  pause_on_battle: boolean;
  systems: StarSystem[];
  planets: Planet[];
  empires: Empire[];
  fleets: Fleet[];
  relations: DiplomaticRelation[];
  active_battles: TacticalState[];
  digest: DigestEntry[];
}
