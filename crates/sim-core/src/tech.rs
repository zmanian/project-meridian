use serde::{Deserialize, Serialize};
use tactical::AscensionPower;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TechDomain {
    Astrophysics,
    Industry,
    Society,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AscensionPath {
    None,
    Psionic,
    Synthetic,
    BioMastery,
    Voidborn,
}

impl AscensionPath {
    pub fn tactical_power(self) -> AscensionPower {
        match self {
            AscensionPath::None => AscensionPower::None,
            AscensionPath::Psionic => AscensionPower::PsionicShift,
            AscensionPath::Synthetic => AscensionPower::SyntheticBoost,
            AscensionPath::BioMastery => AscensionPower::BioRegen,
            AscensionPath::Voidborn => AscensionPower::VoidAnchor,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct TechDef {
    pub id: &'static str,
    pub name: &'static str,
    pub domain: TechDomain,
    pub tier: u8,
    pub cost: f64,
    pub prereqs: &'static [&'static str],
    pub is_rare: bool,
    pub summary: &'static str,
}

fn t(
    id: &'static str,
    name: &'static str,
    domain: TechDomain,
    tier: u8,
    cost: f64,
    prereqs: &'static [&'static str],
    is_rare: bool,
    summary: &'static str,
) -> TechDef {
    TechDef {
        id,
        name,
        domain,
        tier,
        cost,
        prereqs,
        is_rare,
        summary,
    }
}

/// 90 distinct, zero-filler technologies across 3 parallel research domains (30 each, Tiers 1–5 + Rare discoveries).
pub fn tech_catalog() -> Vec<TechDef> {
    use TechDomain::*;
    vec![
        // ===================== ASTROPHYSICS (30 Techs) =====================
        // Tier 1
        t("rail_ballistics", "Rail Ballistics", Astrophysics, 1, 80.0, &[], false, "Unlocks Artillery Frigate & +1 Fleet Attack."),
        t("hyperlane_mapping", "Hyperlane Mapping", Astrophysics, 1, 85.0, &[], false, "+35% Fleet travel speed across hyperlanes."),
        t("orbital_telemetry", "Orbital Telemetry", Astrophysics, 1, 90.0, &[], false, "+15% Research output from Research Spires."),
        t("solar_collectors", "Orbital Solar Arrays", Astrophysics, 1, 80.0, &[], false, "+15% Energy production empire-wide."),
        t("delta_v_burn_tables", "Hohmann Burn Tables", Astrophysics, 1, 95.0, &[], false, "+10% Fleet speed & refined orbital fuel curves."),
        t("deep_space_sensors", "Gravimetric Sensors", Astrophysics, 1, 90.0, &[], false, "+10% Research & improved frontier survey yields."),
        // Tier 2
        t("carrier_doctrine", "Carrier Doctrine", Astrophysics, 2, 210.0, &["rail_ballistics"], false, "Unlocks Carrier class (Effector Screen Δv drain)."),
        t("fusion_thrusters", "Fusion Thrusters", Astrophysics, 2, 220.0, &["hyperlane_mapping"], false, "+20% Fleet speed & +10% Energy."),
        t("zero_point_reactors", "Zero-Point Reactors", Astrophysics, 2, 260.0, &["orbital_telemetry", "rail_ballistics"], false, "+25% Energy & +1 Fleet Attack."),
        t("lagrange_observatories", "Lagrange Observatories", Astrophysics, 2, 210.0, &["deep_space_sensors"], false, "+18% Research empire-wide."),
        t("slingshot_navigation", "Jovian Slingshot AI", Astrophysics, 2, 230.0, &["delta_v_burn_tables"], false, "+15% Fleet speed & +10% Energy."),
        t("antimatter_containment", "Antimatter Bottles", Astrophysics, 2, 250.0, &["solar_collectors"], false, "+20% Energy & +0.5 Exotics/day."),
        // Tier 3
        t("quantum_targeting", "Quantum Targeting", Astrophysics, 3, 460.0, &["carrier_doctrine", "zero_point_reactors"], false, "+1 Attack for all Space & Ground units."),
        t("exotic_harvesting", "Exotic Matter Siphons", Astrophysics, 3, 480.0, &["zero_point_reactors"], false, "+1.5 Exotics/day from controlled exotic systems."),
        t("displacer_optics", "Displacer Wormhole Optics", Astrophysics, 3, 520.0, &["quantum_targeting"], true, "Rare: +1 Fleet Attack & +20% Hyperlane speed."),
        t("effector_warfare", "Effector Counter-Measures", Astrophysics, 3, 540.0, &["orbital_telemetry", "carrier_doctrine"], false, "+20% Research & immunity to Sophon Disruption."),
        t("neutron_harmonics", "Neutron Star Harmonics", Astrophysics, 3, 510.0, &["lagrange_observatories"], true, "Rare: +25% Research & +1.0 Exotics/day."),
        t("dark_forest_cloaking", "Dark Forest Stealth", Astrophysics, 3, 530.0, &["slingshot_navigation"], true, "Rare: +15% Energy & +10% Fleet speed."),
        // Tier 4
        t("dreadnought_hulls", "Dreadnought & GSV Hulls", Astrophysics, 4, 820.0, &["quantum_targeting", "nanocomposite_hulls"], false, "Unlocks Dreadnought Flagship & Culture GSV."),
        t("dark_matter_drives", "Dark Matter Drives", Astrophysics, 4, 920.0, &["exotic_harvesting", "fusion_thrusters"], false, "+30% Energy, +25% Research & +1 Fleet Attack."),
        t("gridfire_capacitors", "Gridfire Capacitors", Astrophysics, 4, 1050.0, &["displacer_optics", "dreadnought_hulls"], true, "Rare: +2 Attack for all Space units."),
        t("tachyon_lances", "Tachyon Spine Arrays", Astrophysics, 4, 960.0, &["quantum_targeting"], false, "+1 Fleet Attack & +15% Research."),
        t("singularity_cores", "Micro-Singularity Cores", Astrophysics, 4, 980.0, &["antimatter_containment", "exotic_harvesting"], false, "+35% Energy & +1.5 Exotics/day."),
        t("sophon_matrices", "Quantum Sophon Matrices", Astrophysics, 4, 940.0, &["effector_warfare"], true, "Rare: +30% Research empire-wide."),
        // Tier 5
        t("hyperspace_fold_gates", "Farcaster Fold Network", Astrophysics, 5, 1850.0, &["dark_matter_drives"], true, "Rare: +60% Fleet speed & +30% Energy (Hyperion)."),
        t("beyond_physics_mastery", "Outer Beyond Physics", Astrophysics, 5, 2200.0, &["gridfire_capacitors", "effector_warfare"], true, "Rare: +40% Research, +2.0 Exotics/day & +1 Atk."),
        t("zero_point_grid_tap", "Energy-Grid Tap", Astrophysics, 5, 1950.0, &["singularity_cores"], false, "+60% Energy empire-wide (Culture Gridfire)."),
        t("applied_astrophysics_i", "Applied Gridfire Mastery I", Astrophysics, 5, 2100.0, &["gridfire_capacitors"], false, "Capstone: +1 Fleet Attack & +15% Research."),
        t("applied_astrophysics_ii", "Applied Gridfire Mastery II", Astrophysics, 5, 2600.0, &["applied_astrophysics_i"], false, "Capstone: +1 Fleet Attack & +20% Energy."),
        t("omega_telemetry", "Omega Cosmology", Astrophysics, 5, 3000.0, &["beyond_physics_mastery"], true, "Rare Capstone: +50% Research & +3.0 Exotics/day."),

        // ===================== INDUSTRY (30 Techs) =====================
        // Tier 1
        t("automated_foundries", "Automated Foundries", Industry, 1, 80.0, &[], false, "+25% Alloy output on all planets."),
        t("deep_core_mining", "Deep Core Mining", Industry, 1, 85.0, &[], false, "+25% Mineral output from Mining districts."),
        t("hydroponic_domes", "Hydroponic Domes", Industry, 1, 85.0, &[], false, "+25% Organics output & faster pop growth."),
        t("modular_prefabs", "Modular Colony Prefabs", Industry, 1, 80.0, &[], false, "+15% Minerals & faster planetary development."),
        t("titanium_bulkheads", "Titanium Bulkheads", Industry, 1, 90.0, &[], false, "+1 Max HP for all Space & Ground units."),
        t("belt_refineries", "Belt Ore Refineries", Industry, 1, 95.0, &[], false, "+15% Alloys & +10% Minerals."),
        // Tier 2
        t("orbital_relays", "Orbital Supply Relays", Industry, 2, 200.0, &["automated_foundries", "deep_core_mining"], false, "-20% Foundry upkeep, +15% Alloys & unlocks Orbitals."),
        t("planetary_engineering", "Planetary Engineering", Industry, 2, 220.0, &["deep_core_mining", "hydroponic_domes"], false, "+2 Max Districts & faster Devastation repair."),
        t("nanocomposite_hulls", "Nanocomposite Hulls", Industry, 2, 250.0, &["orbital_relays", "titanium_bulkheads"], false, "+2 Max HP for all Space & Ground units."),
        t("geothermal_taps", "Mantle Geothermal Taps", Industry, 2, 210.0, &["deep_core_mining"], false, "+20% Energy & +10% Minerals."),
        t("urban_arcologies", "Vertical Arcologies", Industry, 2, 230.0, &["modular_prefabs"], false, "+15% Stability & +10% Alloys."),
        t("asteroid_cracking", "Mass-Driver Ore Cracking", Industry, 2, 240.0, &["belt_refineries"], false, "+25% Minerals empire-wide."),
        // Tier 3
        t("mega_forges", "Zero-G Mega-Forges", Industry, 3, 460.0, &["orbital_relays", "planetary_engineering"], false, "+30% Alloys & +15% Minerals empire-wide."),
        t("siege_engineering", "Siege Engineering", Industry, 3, 440.0, &["nanocomposite_hulls"], false, "+2 HP & +1 Attack for Ground invasion armies."),
        t("orbital_shipyards_mk2", "Automated Orbital Slipways", Industry, 3, 500.0, &["mega_forges"], false, "-1 day Shipyard build time across all planets."),
        t("exotic_metamaterials", "Exotic Metamaterials", Industry, 3, 540.0, &["nanocomposite_hulls", "planetary_engineering"], true, "Rare: +20% Alloys & +1.0 Exotics/day."),
        t("citadel_fortifications", "Citadel Bastion Plating", Industry, 3, 480.0, &["urban_arcologies"], false, "+15% Alloys & stronger chokepoint starbases."),
        t("bio_synthetic_crops", "Synthetic Biosphere Farms", Industry, 3, 470.0, &["hydroponic_domes", "planetary_engineering"], false, "+35% Organics & higher pop ceilings."),
        // Tier 4
        t("ringworld_scaffolding", "Megastructure Scaffolding", Industry, 4, 840.0, &["mega_forges"], false, "+35% Energy, Minerals, and Alloys empire-wide."),
        t("living_metal_armor", "Living Metal Armor", Industry, 4, 880.0, &["nanocomposite_hulls", "exotic_harvesting"], true, "Rare: +3 Max HP for all Space & Ground units."),
        t("dyson_collectors", "Stellar Dyson Collectors", Industry, 4, 980.0, &["ringworld_scaffolding"], false, "+50% Energy empire-wide."),
        t("precursor_alloy_lattice", "Precursor Alloy Lattice", Industry, 4, 1020.0, &["exotic_metamaterials"], true, "Rare: +35% Alloys & +2 Max HP."),
        t("planetary_shield_grids", "Planetary Shield Matrices", Industry, 4, 920.0, &["citadel_fortifications"], false, "+20% Stability & +15% Energy."),
        t("deep_core_reclamation", "Core Reclamation Forges", Industry, 4, 900.0, &["asteroid_cracking", "mega_forges"], false, "+40% Minerals empire-wide."),
        // Tier 5
        t("gsv_matter_compilers", "GSV Matter Compilers", Industry, 5, 1900.0, &["dyson_collectors", "orbital_shipyards_mk2"], true, "Rare: +45% Alloys & Minerals (Culture compilers)."),
        t("planetary_ecumenopolis", "Ecumenopolis Arcologies", Industry, 5, 2150.0, &["ringworld_scaffolding", "exotic_metamaterials"], true, "Rare: +35% All planetary outputs & +2 Max HP."),
        t("orbital_ring_foundry", "Culture Orbital Mega-Ring", Industry, 5, 2000.0, &["ringworld_scaffolding"], false, "+40% Alloys & +25% Energy."),
        t("applied_industry_i", "Matter Compiler Mastery I", Industry, 5, 2100.0, &["gsv_matter_compilers"], false, "Capstone: +25% Alloys & +25% Minerals."),
        t("applied_industry_ii", "Matter Compiler Mastery II", Industry, 5, 2600.0, &["applied_industry_i"], false, "Capstone: +30% Alloys & +2 Max HP."),
        t("omega_megastructures", "Omega Ringworld Architecture", Industry, 5, 3000.0, &["planetary_ecumenopolis"], true, "Rare Capstone: +50% All industrial outputs."),

        // ===================== SOCIETY (30 Techs) =====================
        // Tier 1
        t("colonial_governors", "Autonomous Governors", Society, 1, 75.0, &[], false, "+30% District construction speed & +15% Unity."),
        t("diplomatic_corps", "Diplomatic Corps", Society, 1, 90.0, &[], false, "Unlocks Vassal Subjugation demands & +20% Unity."),
        t("frontier_charters", "Frontier Charters", Society, 1, 85.0, &[], false, "-30% Colonization cost & +10% Unity."),
        t("bureaucratic_uplinks", "Administrative Uplinks", Society, 1, 90.0, &[], false, "+15 Empire Admin Cap (reduces Tall/Wide Sprawl)."),
        t("xeno_linguistics", "Xeno-Linguistics", Society, 1, 80.0, &[], false, "+15% Unity & smoother First Contact diplomacy."),
        t("civic_heritage", "Civic Heritage Archives", Society, 1, 85.0, &[], false, "+20% Unity empire-wide."),
        // Tier 2
        t("vassal_administration", "Vassal Administration", Society, 2, 220.0, &["diplomatic_corps"], false, "Vassals pay +10% extra tribute and stay loyal."),
        t("ascension_gateway", "Ascension Theory", Society, 2, 260.0, &["colonial_governors", "diplomatic_corps"], false, "Unlocks Empire Ascension Paths (Tier I)."),
        t("imperial_logistics", "Imperial Logistics", Society, 2, 230.0, &["frontier_charters", "colonial_governors"], false, "-25% Fleet Energy upkeep & +15 Admin Cap."),
        t("neural_consensus", "Demarchist Consensus", Society, 2, 210.0, &["civic_heritage"], false, "+20% Unity & +10% Stability (Reynolds)."),
        t("adaptive_bureaucracy", "Adaptive Bureaucracy", Society, 2, 240.0, &["bureaucratic_uplinks"], false, "+25 Empire Admin Cap (huge boost for Wide empires)."),
        t("contact_protocols", "Contact Field Manuals", Society, 2, 220.0, &["xeno_linguistics"], false, "+15% Research & +15% Unity (Culture Contact)."),
        // Tier 3
        t("galactic_federations", "Galactic Federations", Society, 3, 460.0, &["vassal_administration"], false, "+30% Unity & +15% Research from diplomatic networks."),
        t("ascension_synthesis", "Ascension Synthesis", Society, 3, 520.0, &["ascension_gateway"], false, "Unlocks Ascension Tier II & +25% Unity."),
        t("special_circumstances_network", "Special Circumstances Directorate", Society, 3, 500.0, &["vassal_administration", "contact_protocols"], true, "Rare: SC Covert Ops complete in 3 days instead of 6."),
        t("landsraad_accords", "Landsraad Diplomatic Accords", Society, 3, 520.0, &["galactic_federations"], false, "+25% Unity & stronger Vassal loyalty (Dune)."),
        t("shroud_cartography", "Shroud Cartography", Society, 3, 540.0, &["ascension_gateway"], true, "Rare: +30% Unity & +1.0 Exotics/day."),
        t("uplift_genetics", "Species Uplift Genetics", Society, 3, 490.0, &["colonial_governors", "neural_consensus"], true, "Rare: +25% Organics & +20% Unity (Children of Time)."),
        // Tier 4
        t("galactic_hegemony", "Galactic Hegemony", Society, 4, 840.0, &["galactic_federations", "imperial_logistics"], false, "+25% Unity, +15% All Resources & +30 Admin Cap."),
        t("apotheosis_protocol", "Apotheosis Protocol", Society, 4, 960.0, &["ascension_synthesis"], false, "Unlocks Ascension Tier III capstone transformation."),
        t("mind_substrate_ethics", "Mind Substrate Symbiosis", Society, 4, 960.0, &["ascension_synthesis", "landsraad_accords"], true, "Rare: +35% Research & Unity empire-wide."),
        t("imperial_memory_imago", "Imago Memory Archives", Society, 4, 920.0, &["landsraad_accords"], true, "Rare: +35% Unity & +25 Admin Cap (A Memory Called Empire)."),
        t("idiran_zeal_doctrine", "Immortal Endurance Doctrine", Society, 4, 900.0, &["imperial_logistics"], true, "Rare: +2 Max HP & +15% Alloys."),
        t("cultural_soft_power", "Pan-Galactic Soft Power", Society, 4, 940.0, &["special_circumstances_network"], false, "+30% Unity & +15% Research."),
        // Tier 5
        t("culture_post_scarcity", "Post-Scarcity Culture", Society, 5, 1850.0, &["galactic_hegemony", "mind_substrate_ethics"], true, "Rare: +40% Unity & +25% All Resources."),
        t("subliming_harmonics", "Subliming Harmonics", Society, 5, 2350.0, &["apotheosis_protocol", "mind_substrate_ethics"], true, "Rare Capstone: +35% All Output, +2 Atk & +2 HP."),
        t("hyper_administration", "Mind-Assisted Administration", Society, 5, 1900.0, &["adaptive_bureaucracy", "galactic_hegemony"], false, "+60 Empire Admin Cap & +25% Unity."),
        t("applied_society_i", "Ascendant Governance I", Society, 5, 2100.0, &["culture_post_scarcity"], false, "Capstone: +30% Unity & +20 Admin Cap."),
        t("applied_society_ii", "Ascendant Governance II", Society, 5, 2600.0, &["applied_society_i"], false, "Capstone: +35% Unity & +15% All Output."),
        t("omega_transcendence", "Omega Subliming Accord", Society, 5, 3000.0, &["subliming_harmonics"], true, "Rare Capstone: +50% Unity & +25% All Output."),
    ]
}

pub fn find_tech(id: &str) -> Option<TechDef> {
    tech_catalog().into_iter().find(|t| t.id == id)
}
