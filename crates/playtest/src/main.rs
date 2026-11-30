use sim_core::{
    narrative::EdictKind,
    tech::{tech_catalog, AscensionPath, TechDomain},
    DistrictType, GalaxyState, GameCommand, GovernorPolicy, SpecialCircumstancesOp, WarGoal,
};
use tactical::{
    AscensionPower, BattleMode, DefenseDoctrine, FleetBlueprint, FleetStructure, MilitaryDoctrine,
    StandingDoctrine, StarClass, SystemLayout, TacticalState, Team, UnitClass, WeaponDoctrine,
};

#[derive(Debug, Clone, Copy)]
enum BotStrategy {
    CultureScience,
    BeltConqueror,
    GuildVoidborn,
}

impl BotStrategy {
    fn name(self) -> &'static str {
        match self {
            BotStrategy::CultureScience => "Culture Contact / Tall Science",
            BotStrategy::BeltConqueror => "Belt Industrial / Wide Conqueror",
            BotStrategy::GuildVoidborn => "Guild Exotics / Wide Voidborn",
        }
    }
}

#[derive(Debug, Default)]
struct CampaignMetrics {
    first_contact_tick: Option<u64>,
    first_colony_tick: Option<u64>,
    ascension_t1_tick: Option<u64>,
    precursor_vault_tick: Option<u64>,
    victory_tick: Option<u64>,
    victory_kind: Option<&'static str>,
    winner_empire_id: Option<u32>,
    wars_declared: usize,
    orbital_battles: usize,
    ground_battles: usize,
    blockaded_planet_days: usize,
    lead_changes: usize,
    was_comeback: bool,
    was_stalemate: bool,
    final_planets: usize,
    final_techs: usize,
    final_empire_size: u32,
    final_admin_cap: u32,
    final_sprawl_pct: f64,
    final_ascension_tier: u8,
    final_alloys: f64,
    final_unity: f64,
    final_exotics: f64,
    final_research_rate: f64,
    final_alloy_rate: f64,
    chapters_resolved: usize,
    anomalies_resolved: usize,
    min_energy: f64,
    min_minerals: f64,
}

fn empire_score(g: &GalaxyState, emp_id: u32) -> f64 {
    let Some(emp) = g.empires.iter().find(|e| e.id == emp_id) else {
        return 0.0;
    };
    let planets = g.planets.iter().filter(|p| p.owner_id == Some(emp_id)).count() as f64;
    let systems = g.systems.iter().filter(|s| s.owner_id == Some(emp_id)).count() as f64;
    let ships: usize = g
        .fleets
        .iter()
        .filter(|f| f.owner_id == emp_id)
        .map(|f| f.units.len())
        .sum();
    planets * 25.0
        + systems * 8.0
        + (emp.unlocked_techs.len() as f64) * 6.0
        + (ships as f64) * 10.0
        + (emp.ascension_tier as f64) * 40.0
}

fn run_campaign_bot(strategy: BotStrategy, seed: u64, max_ticks: u64) -> CampaignMetrics {
    let mut g = GalaxyState::new_with_seed(seed);
    g.pause_on_battle = false;
    let mut m = CampaignMetrics {
        min_energy: f64::MAX,
        min_minerals: f64::MAX,
        ..Default::default()
    };

    // Set opening governor policy by strategy
    let gov = match strategy {
        BotStrategy::CultureScience => GovernorPolicy::ResearchSpire,
        BotStrategy::BeltConqueror => GovernorPolicy::ForgeWorld,
        BotStrategy::GuildVoidborn => GovernorPolicy::Balanced,
    };
    let _ = g.apply_command(GameCommand::SetGovernor {
        empire_id: 1,
        planet_id: 1,
        policy: gov,
    });

    let exploration_route = [2u32, 7, 8, 9, 14, 15, 20, 21, 10, 16, 22, 27];
    let mut route_idx = 0usize;
    let mut prev_war_pairs = 0usize;
    let mut prev_leader: Option<u32> = None;
    let mut leader_at_mid: Option<u32> = None;
    let mut last_owner_change_tick = 1u64;
    let mut prev_ownership: Vec<Option<u32>> = g.systems.iter().map(|s| s.owner_id).collect();

    for _ in 0..max_ticks {
        // 1. Resolve open Story Chapters according to strategy
        let open_ch: Vec<(String, String)> = g.empires[0]
            .story_chapters
            .iter()
            .filter(|c| !c.resolved)
            .map(|c| {
                let cid = match (c.id.as_str(), strategy) {
                    ("ch1_gravity_well", BotStrategy::CultureScience) => "culture_contact",
                    ("ch1_gravity_well", BotStrategy::BeltConqueror) => "expanse_belt",
                    ("ch1_gravity_well", BotStrategy::GuildVoidborn) => "dune_monopoly",
                    ("ch2_dark_forest", BotStrategy::BeltConqueror) => "swordholder",
                    ("ch2_dark_forest", _) => "open_beacon",
                    ("ch3_technocore", BotStrategy::BeltConqueror) => "hyperion_shackles",
                    ("ch3_technocore", _) => "culture_symbiosis",
                    ("ch4_excession", BotStrategy::BeltConqueror) => "claim_excession",
                    ("ch4_excession", _) => "sublime_protocol",
                    _ => c.choices[0].id.as_str(),
                };
                (c.id.clone(), cid.to_string())
            })
            .collect();
        for (ch_id, choice_id) in open_ch {
            if g.apply_command(GameCommand::ResolveStoryChapter {
                empire_id: 1,
                chapter_id: ch_id,
                choice_id,
            })
            .is_ok()
            {
                m.chapters_resolved += 1;
            }
        }

        // 2. Resolve open Anomalies
        let open_anom: Vec<(u32, String)> = g.empires[0]
            .anomalies
            .iter()
            .filter(|a| !a.resolved)
            .map(|a| {
                let choice = match strategy {
                    BotStrategy::BeltConqueror => a.choices[0].id.clone(),
                    _ => a.choices.last().unwrap().id.clone(), // Prioritize Precursor clues & research
                };
                (a.id, choice)
            })
            .collect();
        for (aid, cid) in open_anom {
            if g.apply_command(GameCommand::ResolveAnomaly {
                empire_id: 1,
                anomaly_id: aid,
                choice_id: cid,
            })
            .is_ok()
            {
                m.anomalies_resolved += 1;
            }
        }

        // 3. Claim completed quests
        let claimable: Vec<String> = g.empires[0]
            .quests
            .iter()
            .filter(|q| q.completed && !q.claimed)
            .map(|q| q.id.clone())
            .collect();
        for qid in claimable {
            if g.apply_command(GameCommand::ClaimQuest {
                empire_id: 1,
                quest_id: qid.clone(),
            })
            .is_ok()
                && qid == "precursor_chain"
                && m.precursor_vault_tick.is_none()
            {
                m.precursor_vault_tick = Some(g.tick);
            }
        }

        // 4. Pick Tech in all 3 parallel domains (Astrophysics, Industry, Society)
        let preferred_order: &[&str] = match strategy {
            BotStrategy::CultureScience => &[
                "orbital_telemetry",
                "colonial_governors",
                "bureaucratic_uplinks",
                "diplomatic_corps",
                "ascension_gateway",
                "ascension_synthesis",
                "automated_foundries",
            ],
            BotStrategy::BeltConqueror => &[
                "automated_foundries",
                "deep_core_mining",
                "rail_ballistics",
                "orbital_relays",
                "nanocomposite_hulls",
                "carrier_doctrine",
                "siege_engineering",
                "bureaucratic_uplinks",
            ],
            BotStrategy::GuildVoidborn => &[
                "frontier_charters",
                "bureaucratic_uplinks",
                "deep_core_mining",
                "automated_foundries",
                "orbital_relays",
                "zero_point_reactors",
                "exotic_harvesting",
            ],
        };
        for domain in [TechDomain::Astrophysics, TechDomain::Industry, TechDomain::Society] {
            let is_idle = match domain {
                TechDomain::Astrophysics => g.empires[0].active_astro.is_none(),
                TechDomain::Industry => g.empires[0].active_ind.is_none(),
                TechDomain::Society => g.empires[0].active_soc.is_none(),
            };
            if is_idle {
                let unlocked = g.empires[0].unlocked_techs.clone();
                let pick = preferred_order
                    .iter()
                    .filter_map(|id| tech_catalog().into_iter().find(|t| t.id == *id && t.domain == domain))
                    .find(|t| !unlocked.contains(t.id) && t.prereqs.iter().all(|p| unlocked.contains(*p)))
                    .or_else(|| {
                        tech_catalog()
                            .into_iter()
                            .find(|t| t.domain == domain && !unlocked.contains(t.id) && t.prereqs.iter().all(|p| unlocked.contains(*p)))
                    });
                if let Some(t) = pick {
                    let _ = g.apply_command(GameCommand::SelectTech {
                        empire_id: 1,
                        tech_id: t.id.to_string(),
                    });
                }
            }
        }

        // 5. Ascension & Hub Minds & Orbitals
        if g.empires[0].can_ascend() {
            let path = match strategy {
                BotStrategy::CultureScience => AscensionPath::Psionic,
                BotStrategy::BeltConqueror => AscensionPath::Synthetic,
                BotStrategy::GuildVoidborn => AscensionPath::Voidborn,
            };
            if g.apply_command(GameCommand::ChooseAscension { empire_id: 1, path }).is_ok() {
                m.ascension_t1_tick = Some(g.tick);
            }
        } else if g.empires[0].ascension_tier >= 1 && g.empires[0].ascension_tier < 3 {
            let _ = g.apply_command(GameCommand::AdvanceAscensionTier { empire_id: 1 });
        }

        if g.tick % 12 == 0 {
            if let Some(pid) = g
                .planets
                .iter()
                .find(|p| p.owner_id == Some(1) && p.mind_name.is_none())
                .map(|p| p.id)
            {
                let _ = g.apply_command(GameCommand::CommissionMind {
                    empire_id: 1,
                    planet_id: pid,
                });
            }
            if matches!(strategy, BotStrategy::GuildVoidborn | BotStrategy::CultureScience) {
                let _ = g.apply_command(GameCommand::ConstructOrbital {
                    empire_id: 1,
                    system_id: 1,
                });
            }
        }

        // 6. Explore & Colonize (Tall Science caps at 3 worlds to stay near 0% Sprawl)
        if let Some(f) = g.fleets.iter().find(|f| f.owner_id == 1 && f.path.is_empty() && f.locked_battle_id.is_none()) {
            let fid = f.id;
            if route_idx < exploration_route.len() {
                let target = exploration_route[route_idx];
                route_idx += 1;
                let _ = g.apply_command(GameCommand::MoveFleet {
                    empire_id: 1,
                    fleet_id: fid,
                    target_system_id: target,
                });
            }
        }

        let owned_planets = g.planets.iter().filter(|p| p.owner_id == Some(1)).count();
        let can_colonize_more = !matches!(strategy, BotStrategy::CultureScience) || owned_planets < 3;
        let colonizable: Option<u32> = if can_colonize_more {
            g.planets
                .iter()
                .find(|p| {
                    p.owner_id.is_none()
                        && g.systems
                            .iter()
                            .any(|s| s.id == p.system_id && s.owner_id == Some(1) && !s.hidden_until_precursor)
                })
                .map(|p| p.id)
        } else {
            None
        };
        if let Some(pid) = colonizable {
            if g.apply_command(GameCommand::ColonizePlanet {
                empire_id: 1,
                planet_id: pid,
            })
            .is_ok()
                && m.first_colony_tick.is_none()
            {
                m.first_colony_tick = Some(g.tick);
            }
        }

        // 7. Strategy-specific mid-game actions (Edicts, SC Ops, War)
        if g.tick == 35 {
            let edict = match strategy {
                BotStrategy::CultureScience => EdictKind::ResearchGrants,
                BotStrategy::BeltConqueror => EdictKind::FoundryOverdrive,
                BotStrategy::GuildVoidborn => EdictKind::SurveyThrusters,
            };
            let _ = g.apply_command(GameCommand::ActivateEdict {
                empire_id: 1,
                edict,
            });
        }

        if matches!(strategy, BotStrategy::CultureScience)
            && g.empires[0].discovered_empires.contains(&3)
        {
            let _ = g.apply_command(GameCommand::RunSpecialCircumstances {
                empire_id: 1,
                target_empire_id: 3,
                op: SpecialCircumstancesOp::CulturalHegemony,
            });
        }

        if matches!(strategy, BotStrategy::BeltConqueror)
            && g.tick >= 50
            && g.empires[0].discovered_empires.contains(&2)
            && !g.are_at_war(1, 2)
        {
            let _ = g.apply_command(GameCommand::DeclareWar {
                empire_id: 1,
                target_empire_id: 2,
                goal: WarGoal::ClaimSystems,
            });
        }

        // Auto-resolve any tactical battles spawned during headless sim (including AI vs AI!)
        let battle_ids: Vec<(u32, BattleMode)> =
            g.active_battles.iter().map(|b| (b.id, b.mode)).collect();
        for (bid, mode) in battle_ids {
            if g.apply_command(GameCommand::AutoResolveBattle {
                empire_id: 1,
                battle_id: bid,
            })
            .is_ok()
            {
                match mode {
                    BattleMode::Space => m.orbital_battles += 1,
                    BattleMode::Ground => m.ground_battles += 1,
                }
            }
        }

        // Player Conqueror bot actively builds ships, sabotages shields, & launches orbital + ground invasions!
        if matches!(strategy, BotStrategy::BeltConqueror) {
            if g.empires[0].resources.alloys >= 50.0 {
                if let Some(pid) = g.planets.iter().find(|p| p.owner_id == Some(1)).map(|p| p.id) {
                    let _ = g.apply_command(GameCommand::BuildShip {
                        empire_id: 1,
                        planet_id: pid,
                        class: UnitClass::Cruiser,
                    });
                }
            }
            if g.tick == 52 && g.empires[0].discovered_empires.contains(&2) {
                let _ = g.apply_command(GameCommand::RunSpecialCircumstances {
                    empire_id: 1,
                    target_empire_id: 2,
                    op: SpecialCircumstancesOp::SabotageShields,
                });
            }
            // Launch Ground Invasion if holding orbit over an enemy planet!
            let inv_pid = g
                .planets
                .iter()
                .find(|p| {
                    !p.is_orbital
                        && p.owner_id
                            .map(|o| o != 1 && g.are_at_war(1, o))
                            .unwrap_or(false)
                        && g.fleets
                            .iter()
                            .any(|f| f.owner_id == 1 && f.system_id == p.system_id && f.locked_battle_id.is_none())
                        && !g
                            .fleets
                            .iter()
                            .any(|f| f.owner_id != 1 && f.system_id == p.system_id && g.are_at_war(1, f.owner_id))
                })
                .map(|p| p.id);
            if let Some(pid) = inv_pid {
                let _ = g.apply_command(GameCommand::InvadePlanet {
                    empire_id: 1,
                    planet_id: pid,
                    loadout: Some(sim_core::InvasionDoctrine::SiegeBreaker),
                });
            }
            if g.tick >= 55 {
                if let Some(enemy_sys) = g
                    .systems
                    .iter()
                    .find(|s| s.owner_id.map(|o| g.are_at_war(1, o)).unwrap_or(false))
                    .map(|s| s.id)
                {
                    if let Some(fid) = g
                        .fleets
                        .iter()
                        .find(|f| f.owner_id == 1 && f.path.is_empty() && f.locked_battle_id.is_none())
                        .map(|f| f.id)
                    {
                        let _ = g.apply_command(GameCommand::MoveFleet {
                            empire_id: 1,
                            fleet_id: fid,
                            target_system_id: enemy_sys,
                        });
                    }
                }
            }
        }

        // Track wars, blockades, lead changes, territory shifts & victory conditions
        let cur_wars = g
            .relations
            .iter()
            .filter(|r| matches!(r.state, sim_core::RelationState::AtWar { .. }))
            .count();
        if cur_wars > prev_war_pairs {
            m.wars_declared += cur_wars - prev_war_pairs;
        }
        prev_war_pairs = cur_wars;

        m.blockaded_planet_days += g
            .planets
            .iter()
            .filter(|p| p.owner_id.is_some() && !p.supply_connected)
            .count();

        let cur_ownership: Vec<Option<u32>> = g.systems.iter().map(|s| s.owner_id).collect();
        if cur_ownership != prev_ownership {
            last_owner_change_tick = g.tick;
            prev_ownership = cur_ownership;
        }

        if g.tick % 10 == 0 {
            let leader = [1u32, 2, 3, 4]
                .into_iter()
                .max_by(|a, b| {
                    empire_score(&g, *a)
                        .partial_cmp(&empire_score(&g, *b))
                        .unwrap_or(std::cmp::Ordering::Equal)
                });
            if prev_leader.is_some() && leader != prev_leader {
                m.lead_changes += 1;
            }
            prev_leader = leader;
            if g.tick == 60 {
                leader_at_mid = leader;
            }
        }

        // Check victory conditions (Subliming, Hegemony, or Tech Singularity)
        if m.victory_tick.is_none() {
            for emp in &g.empires {
                if emp.archetype == sim_core::EmpireArchetype::StagnantAscendancy {
                    continue;
                }
                let owned_sys = g.systems.iter().filter(|s| s.owner_id == Some(emp.id)).count();
                let vassals = g
                    .relations
                    .iter()
                    .filter(|r| {
                        matches!(
                            r.state,
                            sim_core::RelationState::Vassal { overlord_id, .. } if overlord_id == emp.id
                        )
                    })
                    .count();
                if emp.ascension_tier >= 3 && emp.story_flags.contains("subliming_path") {
                    m.victory_tick = Some(g.tick);
                    m.victory_kind = Some("Subliming");
                    m.winner_empire_id = Some(emp.id);
                    break;
                } else if owned_sys >= 15 || vassals >= 2 {
                    m.victory_tick = Some(g.tick);
                    m.victory_kind = Some("Hegemony");
                    m.winner_empire_id = Some(emp.id);
                    break;
                } else if emp.unlocked_techs.len() >= 48 && emp.precursor_relic_unlocked {
                    m.victory_tick = Some(g.tick);
                    m.victory_kind = Some("Singularity");
                    m.winner_empire_id = Some(emp.id);
                    break;
                }
            }
            if m.victory_tick.is_some() {
                break;
            }
        }

        // Track milestones & minimums
        if m.first_contact_tick.is_none() && !g.empires[0].discovered_empires.is_empty() {
            m.first_contact_tick = Some(g.tick);
        }
        m.min_energy = m.min_energy.min(g.empires[0].resources.energy);
        m.min_minerals = m.min_minerals.min(g.empires[0].resources.minerals);

        // Occasional manual district if floating minerals
        if g.empires[0].resources.minerals > 120.0 {
            let dt = match strategy {
                BotStrategy::CultureScience => DistrictType::ResearchSpire,
                BotStrategy::BeltConqueror => DistrictType::Foundry,
                BotStrategy::GuildVoidborn => DistrictType::Generator,
            };
            let _ = g.apply_command(GameCommand::QueueDistrict {
                empire_id: 1,
                planet_id: 1,
                district: dt,
            });
        }

        g.step_tick();
    }

    let final_leader = m.winner_empire_id.or_else(|| {
        [1u32, 2, 3, 4].into_iter().max_by(|a, b| {
            empire_score(&g, *a)
                .partial_cmp(&empire_score(&g, *b))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
    });
    m.was_comeback = leader_at_mid.is_some() && final_leader.is_some() && leader_at_mid != final_leader;
    m.was_stalemate = m.victory_tick.is_none() && (g.tick.saturating_sub(last_owner_change_tick) >= 40);

    m.final_planets = g.planets.iter().filter(|p| p.owner_id == Some(1)).count();
    m.final_techs = g.empires[0].unlocked_techs.len();
    m.final_empire_size = g.empires[0].empire_size;
    m.final_admin_cap = g.empires[0].admin_cap;
    m.final_sprawl_pct = g.empires[0].sprawl_penalty_pct;
    m.final_ascension_tier = g.empires[0].ascension_tier;
    m.final_alloys = g.empires[0].resources.alloys;
    m.final_unity = g.empires[0].resources.unity;
    m.final_exotics = g.empires[0].resources.exotics;
    m.final_research_rate = g.empires[0].net_income.research;
    m.final_alloy_rate = g.empires[0].net_income.alloys;
    m
}

use std::time::Instant;

fn run_orbital_balance_suite(trials_per_scenario: u64) {
    println!(
        "\n================ ORBITAL TACTICAL BALANCE ({} Battles) ================",
        trials_per_scenario * 3
    );
    let scenarios = [
        (
            "Mirror Mid-Game (Corv/Cruiser/Arty vs Mirror)",
            vec![UnitClass::Corvette, UnitClass::Cruiser, UnitClass::Artillery],
            vec![UnitClass::Corvette, UnitClass::Cruiser, UnitClass::Artillery],
            0,
            0,
        ),
        (
            "GSV + Escorts vs Dreadnought + Escorts",
            vec![UnitClass::GSV, UnitClass::Corvette, UnitClass::Cruiser],
            vec![UnitClass::Dreadnought, UnitClass::Corvette, UnitClass::Cruiser],
            1,
            1,
        ),
        (
            "Tech +1 Advantage vs Baseline Defender",
            vec![UnitClass::Corvette, UnitClass::Cruiser, UnitClass::Artillery],
            vec![UnitClass::Corvette, UnitClass::Cruiser, UnitClass::Artillery],
            1,
            0,
        ),
    ];

    for (label, atk_u, def_u, atk_tech, def_tech) in scenarios {
        let mut atk_wins = 0u64;
        let mut total_turns = 0u64;
        let mut by_star = [(0u64, 0u64); 4]; // (wins, total)

        for seed in 1..=trials_per_scenario {
            let layout = SystemLayout::generate("TestSys", seed.wrapping_mul(131));
            let star_idx = match layout.star_class {
                StarClass::RedDwarf => 0,
                StarClass::YellowMainSequence => 1,
                StarClass::BlueGiant => 2,
                StarClass::NeutronStar => 3,
            };
            let atk = FleetBlueprint {
                empire_id: 1,
                units: atk_u.clone(),
                tech_attack_bonus: atk_tech,
                tech_hp_bonus: 0,
                ascension: AscensionPower::None,
                doctrine: StandingDoctrine::Aggressive,
                military: MilitaryDoctrine::default(),
            };
            let def = FleetBlueprint {
                empire_id: 2,
                units: def_u.clone(),
                tech_attack_bonus: def_tech,
                tech_hp_bonus: 0,
                ascension: AscensionPower::None,
                doctrine: StandingDoctrine::Aggressive,
                military: MilitaryDoctrine::default(),
            };
            let mut state = TacticalState::new(
                1,
                1,
                None,
                format!("{:?}", layout.star_class),
                BattleMode::Space,
                seed,
                Some(layout),
                &atk,
                &def,
            );
            let outcome = state.auto_resolve(StandingDoctrine::Aggressive, StandingDoctrine::Aggressive);
            by_star[star_idx].1 += 1;
            if outcome.winner == Team::Attacker {
                atk_wins += 1;
                by_star[star_idx].0 += 1;
            }
            total_turns += outcome.turns_played as u64;
        }
        println!(
            "  {:<46} | Atk Win: {:>5.1}% | Avg Turns: {:.2}",
            label,
            (atk_wins as f64 / trials_per_scenario as f64) * 100.0,
            total_turns as f64 / trials_per_scenario as f64
        );
        println!(
            "     By Star: Red {:.0}% · Yellow {:.0}% · Blue {:.0}% · Neutron {:.0}%",
            (by_star[0].0 as f64 / by_star[0].1.max(1) as f64) * 100.0,
            (by_star[1].0 as f64 / by_star[1].1.max(1) as f64) * 100.0,
            (by_star[2].0 as f64 / by_star[2].1.max(1) as f64) * 100.0,
            (by_star[3].0 as f64 / by_star[3].1.max(1) as f64) * 100.0,
        );
    }
}

fn run_ground_balance_suite(trials_per_mode: u64) {
    println!(
        "\n================ GROUND LOADOUT & SHIELD BALANCE ({} Invasions) =======",
        trials_per_mode * 4
    );
    let setups = [
        (
            "Combined Arms (Shields UP)",
            vec![UnitClass::Infantry, UnitClass::Armor, UnitClass::SiegeArtillery, UnitClass::Infantry],
            false,
        ),
        (
            "Combined Arms + SC Sabotage + Bombard",
            vec![UnitClass::Infantry, UnitClass::Armor, UnitClass::SiegeArtillery, UnitClass::Infantry],
            true,
        ),
        (
            "Siege Breaker + SC Sabotage + Bombard",
            vec![UnitClass::SiegeArtillery, UnitClass::SiegeArtillery, UnitClass::Armor, UnitClass::Armor],
            true,
        ),
        (
            "Surgical Strike (Shields UP, Low Collateral)",
            vec![UnitClass::Infantry, UnitClass::Armor, UnitClass::Specialist, UnitClass::Specialist],
            false,
        ),
    ];

    for (label, atk_units, sabotaged) in setups {
        let mut def_wins = 0u64;
        let mut total_dev = 0.0;
        let mut total_turns = 0u64;

        for seed in 1..=trials_per_mode {
            let atk = FleetBlueprint {
                empire_id: 1,
                units: atk_units.clone(),
                tech_attack_bonus: 0,
                tech_hp_bonus: 0,
                ascension: AscensionPower::None,
                doctrine: StandingDoctrine::Aggressive,
                military: MilitaryDoctrine::default(),
            };
            let def = FleetBlueprint {
                empire_id: 2,
                units: vec![UnitClass::Infantry, UnitClass::Armor, UnitClass::Infantry],
                tech_attack_bonus: 0,
                tech_hp_bonus: 2,
                ascension: AscensionPower::None,
                doctrine: StandingDoctrine::Defensive,
                military: MilitaryDoctrine::default(),
            };
            let mut state = TacticalState::new(
                1,
                10,
                Some(4),
                "Fortress World".into(),
                BattleMode::Ground,
                seed,
                None,
                &atk,
                &def,
            );
            if sabotaged {
                state.sabotage_planetary_shields();
            }
            let mut guard = 0;
            while state.outcome.is_none() && guard < 40 {
                if sabotaged
                    && state.active_team == Team::Attacker
                    && state.orbital_bombardments_left > 0
                    && !state.orbital_bombardment_used_this_turn
                {
                    if let Some(target_pos) = state
                        .units
                        .iter()
                        .find(|u| u.hp > 0 && u.team == Team::Defender)
                        .map(|u| u.pos)
                    {
                        let _ = state.apply_action(tactical::TacticalAction::OrbitalBombard {
                            target: target_pos,
                        });
                    }
                }
                let doc = if state.active_team == Team::Attacker {
                    StandingDoctrine::Aggressive
                } else {
                    StandingDoctrine::Defensive
                };
                state.run_ai_turn(doc);
                guard += 1;
            }
            let outcome = state.outcome.clone().unwrap();
            if outcome.winner == Team::Defender {
                def_wins += 1;
            }
            total_dev += outcome.planet_devastation;
            total_turns += outcome.turns_played as u64;
        }
        println!(
            "  {:<44} | Def Win: {:>5.1}% | Avg Devastation: {:>5.1}% | Avg Turns: {:.2}",
            label,
            (def_wins as f64 / trials_per_mode as f64) * 100.0,
            total_dev / trials_per_mode as f64,
            total_turns as f64 / trials_per_mode as f64
        );
    }
}

fn run_doctrine_and_ascension_suite(trials: u64) {
    println!(
        "\n================ FLEET DOCTRINE, REFIT & POST-ASCENSION DOMINANCE ({} Battles) ===",
        trials * 9
    );

    let swarm = vec![
        UnitClass::Corvette,
        UnitClass::Corvette,
        UnitClass::Corvette,
        UnitClass::Corvette,
        UnitClass::Carrier,
        UnitClass::Carrier,
    ];
    let line = vec![
        UnitClass::Cruiser,
        UnitClass::Cruiser,
        UnitClass::Artillery,
        UnitClass::Artillery,
    ];
    let titans = vec![UnitClass::Dreadnought, UnitClass::Dreadnought, UnitClass::Cruiser];
    let gsv_titans = vec![UnitClass::GSV, UnitClass::Dreadnought, UnitClass::Cruiser];

    let doc = |s, w, d, asc, pa, refit| MilitaryDoctrine {
        structure: s,
        weapon: w,
        defense: d,
        ascension_tier: asc,
        post_ascension_techs: pa,
        refitting: refit,
    };

    let matchups: Vec<(&str, Vec<UnitClass>, MilitaryDoctrine, i32, Vec<UnitClass>, MilitaryDoctrine, i32)> = vec![
        (
            "Swarm+Carriers (Energy/PhaseCloak) vs Titans (Antimatter/Armor)",
            swarm.clone(),
            doc(FleetStructure::SwarmCarriers, WeaponDoctrine::Energy, DefenseDoctrine::PhaseCloak, 0, 0, false),
            1,
            titans.clone(),
            doc(FleetStructure::CapitalTitans, WeaponDoctrine::Antimatter, DefenseDoctrine::ReactiveArmor, 0, 0, false),
            1,
        ),
        (
            "Titans (Antimatter/Armor) vs Line (Energy/Shields)",
            titans.clone(),
            doc(FleetStructure::CapitalTitans, WeaponDoctrine::Antimatter, DefenseDoctrine::ReactiveArmor, 0, 0, false),
            1,
            line.clone(),
            doc(FleetStructure::LineCruisers, WeaponDoctrine::Energy, DefenseDoctrine::Shields, 0, 0, false),
            1,
        ),
        (
            "Line (Missiles/Shields) vs Line (Energy/PointDefense)",
            line.clone(),
            doc(FleetStructure::LineCruisers, WeaponDoctrine::Missiles, DefenseDoctrine::Shields, 0, 0, false),
            1,
            line.clone(),
            doc(FleetStructure::LineCruisers, WeaponDoctrine::Energy, DefenseDoctrine::PointDefense, 0, 0, false),
            1,
        ),
        (
            "Line (Nanotech/Armor) vs Titans (Antimatter/Armor)",
            line.clone(),
            doc(FleetStructure::LineCruisers, WeaponDoctrine::Nanotech, DefenseDoctrine::ReactiveArmor, 0, 0, false),
            1,
            titans.clone(),
            doc(FleetStructure::CapitalTitans, WeaponDoctrine::Antimatter, DefenseDoctrine::ReactiveArmor, 0, 0, false),
            1,
        ),
        (
            "Swarm (Missiles/PointDef) vs Swarm (Energy/PhaseCloak)",
            swarm.clone(),
            doc(FleetStructure::SwarmCarriers, WeaponDoctrine::Missiles, DefenseDoctrine::PointDefense, 0, 0, false),
            1,
            swarm.clone(),
            doc(FleetStructure::SwarmCarriers, WeaponDoctrine::Energy, DefenseDoctrine::PhaseCloak, 0, 0, false),
            1,
        ),
        (
            "MID-REFIT PENALTY: Refitting Line vs Ready Mirror Line",
            line.clone(),
            doc(FleetStructure::LineCruisers, WeaponDoctrine::Energy, DefenseDoctrine::Shields, 0, 0, true),
            1,
            line.clone(),
            doc(FleetStructure::LineCruisers, WeaponDoctrine::Energy, DefenseDoctrine::Shields, 0, 0, false),
            1,
        ),
        (
            "POST-ASCENSION T2 (1 PA Tech) vs Maxed Pre-Ascension (+3 Tech Counter)",
            line.clone(),
            doc(FleetStructure::LineCruisers, WeaponDoctrine::Energy, DefenseDoctrine::Shields, 2, 1, false),
            2,
            titans.clone(),
            doc(FleetStructure::CapitalTitans, WeaponDoctrine::Antimatter, DefenseDoctrine::Shields, 0, 0, false),
            3,
        ),
        (
            "POST-ASCENSION T3 GSV (3 PA Techs) vs Maxed Pre-Ascension (+4 Tech Counter)",
            gsv_titans.clone(),
            doc(FleetStructure::CapitalTitans, WeaponDoctrine::Nanotech, DefenseDoctrine::PhaseCloak, 3, 3, false),
            3,
            swarm.clone(),
            doc(FleetStructure::SwarmCarriers, WeaponDoctrine::Energy, DefenseDoctrine::PhaseCloak, 0, 0, false),
            4,
        ),
        (
            "POST-ASCENSION vs POST-ASCENSION (Counter Doctrine Still Matters!)",
            line.clone(),
            doc(FleetStructure::LineCruisers, WeaponDoctrine::Energy, DefenseDoctrine::PointDefense, 3, 2, false),
            3,
            line.clone(),
            doc(FleetStructure::LineCruisers, WeaponDoctrine::Missiles, DefenseDoctrine::ReactiveArmor, 3, 2, false),
            3,
        ),
    ];

    for (label, atk_u, atk_doc, atk_t, def_u, def_doc, def_t) in matchups {
        let mut atk_wins = 0u64;
        let mut total_turns = 0u64;
        let mut total_atk_surv = 0u64;
        for seed in 1..=trials {
            let layout = SystemLayout::generate("DocSys", seed.wrapping_mul(313));
            let atk = FleetBlueprint {
                empire_id: 1,
                units: atk_u.clone(),
                tech_attack_bonus: atk_t,
                tech_hp_bonus: atk_t,
                ascension: if atk_doc.ascension_tier >= 1 { AscensionPower::PsionicShift } else { AscensionPower::None },
                doctrine: StandingDoctrine::Aggressive,
                military: atk_doc,
            };
            let def = FleetBlueprint {
                empire_id: 2,
                units: def_u.clone(),
                tech_attack_bonus: def_t,
                tech_hp_bonus: def_t,
                ascension: if def_doc.ascension_tier >= 1 { AscensionPower::SyntheticBoost } else { AscensionPower::None },
                doctrine: StandingDoctrine::Aggressive,
                military: def_doc,
            };
            let mut state = TacticalState::new(
                1,
                1,
                None,
                format!("{:?}", layout.star_class),
                BattleMode::Space,
                seed,
                Some(layout),
                &atk,
                &def,
            );
            let outcome = state.auto_resolve(StandingDoctrine::Aggressive, StandingDoctrine::Aggressive);
            if outcome.winner == Team::Attacker {
                atk_wins += 1;
            }
            total_turns += outcome.turns_played as u64;
            total_atk_surv += outcome.attacker_survivors.len() as u64;
        }
        println!(
            "  {:<74} | Atk Win: {:>5.1}% | Surv: {:.1} | Turns: {:.2}",
            label,
            (atk_wins as f64 / trials as f64) * 100.0,
            total_atk_surv as f64 / trials as f64,
            total_turns as f64 / trials as f64
        );
    }
}

fn main() {
    let t0 = Instant::now();
    println!("╔══════════════════════════════════════════════════════════════════════╗");
    println!("║    PROJECT MERIDIAN — MASS-SCALE MONTE CARLO PLAYTEST (3,300 SIMS)   ║");
    println!("╚══════════════════════════════════════════════════════════════════════╝");

    let campaign_seeds = 50u64;
    println!(
        "\n================ {} FULL 200-DAY CAMPAIGNS — FUN & DRAMA TELEMETRY =======",
        campaign_seeds * 3
    );
    for strat in [
        BotStrategy::CultureScience,
        BotStrategy::BeltConqueror,
        BotStrategy::GuildVoidborn,
    ] {
        let mut wars = 0.0;
        let mut space_b = 0.0;
        let mut ground_b = 0.0;
        let mut blockades = 0.0;
        let mut lead_chg = 0.0;
        let mut comebacks = 0u64;
        let mut stalemates = 0u64;
        let mut victories = 0u64;
        let mut player_wins = 0u64;
        let mut sum_vic_day = 0.0;
        let mut sum_techs = 0.0;
        let mut sum_planets = 0.0;
        let mut sum_size = 0.0;
        let mut sum_cap = 0.0;
        let mut sum_sprawl = 0.0;

        for s in 1..=campaign_seeds {
            let m = run_campaign_bot(strat, 10000 + s * 7919, 200);
            wars += m.wars_declared as f64;
            space_b += m.orbital_battles as f64;
            ground_b += m.ground_battles as f64;
            blockades += m.blockaded_planet_days as f64;
            lead_chg += m.lead_changes as f64;
            sum_techs += m.final_techs as f64;
            sum_planets += m.final_planets as f64;
            sum_size += m.final_empire_size as f64;
            sum_cap += m.final_admin_cap as f64;
            sum_sprawl += m.final_sprawl_pct;
            if m.was_comeback {
                comebacks += 1;
            }
            if m.was_stalemate {
                stalemates += 1;
            }
            if let Some(vt) = m.victory_tick {
                victories += 1;
                sum_vic_day += vt as f64;
                if m.winner_empire_id == Some(1) {
                    player_wins += 1;
                }
            }
        }
        let n = campaign_seeds as f64;
        let avg_vic = if victories > 0 {
            format!("Day {:.1}", sum_vic_day / victories as f64)
        } else {
            "None".into()
        };
        println!("\n▶ {}", strat.name());
        println!(
            "  Conflict | Wars: {:.2}/game | Orbital Battles: {:.2} | Ground: {:.2} | Blockade-Days: {:.1}",
            wars / n,
            space_b / n,
            ground_b / n,
            blockades / n
        );
        println!(
            "  Drama    | Lead Changes: {:.2} | Comeback Rate: {:>4.1}% | Stalemate Rate: {:>4.1}% | Techs: {:.1}/90",
            lead_chg / n,
            (comebacks as f64 / n) * 100.0,
            (stalemates as f64 / n) * 100.0,
            sum_techs / n
        );
        println!(
            "  Sprawl   | Planets: {:.1} | Empire Size: {:.0}/{:.0} (+{:.0}% Tech/Asc Cost)",
            sum_planets / n,
            sum_size / n,
            sum_cap / n,
            sum_sprawl / n
        );
        println!(
            "  Endgame  | Victory Rate: {:>4.1}% (Player Win: {:>4.1}%) | Avg Time to Victory: {}",
            (victories as f64 / n) * 100.0,
            (player_wins as f64 / n) * 100.0,
            avg_vic
        );
    }

    run_doctrine_and_ascension_suite(500);
    run_orbital_balance_suite(1000);
    run_ground_balance_suite(500);

    let mut counts = [0u32; 4];
    for s in 1..=1000u64 {
        let l = SystemLayout::generate("Sys", s * 997);
        match l.star_class {
            StarClass::RedDwarf => counts[0] += 1,
            StarClass::YellowMainSequence => counts[1] += 1,
            StarClass::BlueGiant => counts[2] += 1,
            StarClass::NeutronStar => counts[3] += 1,
        }
    }
    println!(
        "\n================ PROCEDURAL GALAXY DISTRIBUTION (1,000 Stars) ========="
    );
    println!(
        "  RedDwarf: {:.1}% | YellowMainSeq: {:.1}% | BlueGiant: {:.1}% | NeutronStar: {:.1}%",
        counts[0] as f64 / 10.0,
        counts[1] as f64 / 10.0,
        counts[2] as f64 / 10.0,
        counts[3] as f64 / 10.0
    );
    println!("\nCompleted 4,300 total simulations in {:.2?}!", t0.elapsed());
}
