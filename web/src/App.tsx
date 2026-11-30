import React, { useEffect, useMemo, useRef, useState } from 'react';
import { ArtGalleryModal } from './components/ArtGalleryModal';
import { GalaxyMap } from './components/GalaxyMap';
import { PlanetView } from './components/PlanetView';
import { SystemView } from './components/SystemView';
import { TacticalView } from './components/TacticalView';
import {
  ActionPreview,
  AscensionPath,
  CrdtMetadata,
  DefenseDoctrine,
  DistrictType,
  EdictKind,
  FleetStructure,
  GalaxyState,
  GovernorPolicy,
  InvasionDoctrine,
  ReachableTile,
  SpecialCircumstancesOp,
  StarSystem,
  TechDef,
  UnitClass,
  WeaponDoctrine,
} from './types';

type Tab = 'system' | 'planets' | 'tech' | 'quests' | 'diplomacy' | 'digest';

const PLAYER_EMPIRE_ID = 1;
const WS_URL = `${window.location.protocol === 'https:' ? 'wss:' : 'ws:'}//${window.location.host}/ws`;

export const App: React.FC = () => {
  const wsRef = useRef<WebSocket | null>(null);
  const [connected, setConnected] = useState(false);
  const [galaxy, setGalaxy] = useState<GalaxyState | null>(null);
  const [techTree, setTechTree] = useState<TechDef[]>([]);
  const [crdt, setCrdt] = useState<CrdtMetadata | null>(null);
  const [empireNote, setEmpireNote] = useState('');
  const [errorBanner, setErrorBanner] = useState<string | null>(null);

  const [tab, setTab] = useState<Tab>('planets');
  const [viewMode, setViewMode] = useState<'galaxy' | 'system' | 'planet'>('galaxy');
  const [showArtGallery, setShowArtGallery] = useState(false);
  const [selectedPlanetId, setSelectedPlanetId] = useState<number | null>(1);
  const [techDomainTab, setTechDomainTab] = useState<'Astrophysics' | 'Industry' | 'Society'>('Astrophysics');
  const [draftStructure, setDraftStructure] = useState<FleetStructure | null>(null);
  const [draftWeapon, setDraftWeapon] = useState<WeaponDoctrine | null>(null);
  const [draftDefense, setDraftDefense] = useState<DefenseDoctrine | null>(null);
  const [selectedSystemId, setSelectedSystemId] = useState<number | null>(1);
  const [selectedFleetId, setSelectedFleetId] = useState<number | null>(1);
  const [showBattleId, setShowBattleId] = useState<number | null>(null);
  const [openAnomalyId, setOpenAnomalyId] = useState<number | null>(null);
  const [dismissedChapterId, setDismissedChapterId] = useState<string | null>(null);
  const [actionPreview, setActionPreview] = useState<ActionPreview | null>(null);
  const [reachableTiles, setReachableTiles] = useState<ReachableTile[]>([]);

  useEffect(() => {
    const ws = new WebSocket(WS_URL);
    wsRef.current = ws;

    ws.onopen = () => setConnected(true);
    ws.onclose = () => setConnected(false);
    ws.onmessage = (ev) => {
      const msg = JSON.parse(ev.data);
      if (msg.type === 'StateUpdate') {
        setGalaxy(msg.state);
        setTechTree(msg.tech_tree);
        setCrdt(msg.crdt);
        setEmpireNote(msg.empire_note ?? '');
        if (msg.state.active_battles.length > 0 && showBattleId === null) {
          setShowBattleId(msg.state.active_battles[0].id);
        }
      } else if (msg.type === 'ActionPreviewResult') {
        setActionPreview(msg.preview);
      } else if (msg.type === 'ReachableTilesResult') {
        setReachableTiles(msg.tiles);
      } else if (msg.type === 'Error') {
        setErrorBanner(msg.message);
        setTimeout(() => setErrorBanner(null), 4000);
      }
    };

    return () => ws.close();
  }, []);

  const send = (payload: unknown) => {
    if (wsRef.current && wsRef.current.readyState === WebSocket.OPEN) {
      wsRef.current.send(JSON.stringify(payload));
    }
  };

  const sendCommand = (command: unknown) => send({ type: 'Command', command });

  const player = useMemo(
    () => galaxy?.empires.find((e) => e.id === PLAYER_EMPIRE_ID) ?? null,
    [galaxy],
  );

  const selectedSystem = useMemo(
    () => galaxy?.systems.find((s) => s.id === selectedSystemId) ?? null,
    [galaxy, selectedSystemId],
  );

  const selectedPlanet = useMemo(
    () => galaxy?.planets.find((p) => p.id === selectedPlanetId) ?? null,
    [galaxy, selectedPlanetId],
  );

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        setViewMode((prev) => (prev === 'planet' ? 'system' : 'galaxy'));
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);

  const activeBattle = useMemo(() => {
    if (!galaxy || galaxy.active_battles.length === 0) return null;
    return galaxy.active_battles.find((b) => b.id === showBattleId) ?? galaxy.active_battles[0];
  }, [galaxy, showBattleId]);

  const handleSelectSystem = (sys: StarSystem) => {
    if (selectedFleetId !== null && galaxy) {
      const fleet = galaxy.fleets.find(
        (f) => f.id === selectedFleetId && f.owner_id === PLAYER_EMPIRE_ID,
      );
      if (fleet && fleet.system_id !== sys.id) {
        sendCommand({
          MoveFleet: {
            empire_id: PLAYER_EMPIRE_ID,
            fleet_id: fleet.id,
            target_system_id: sys.id,
          },
        });
      }
    }
    setSelectedSystemId(sys.id);
    setTab('system');
  };

  if (!galaxy || !player) {
    return (
      <div className="loading-screen">
        <h1>PROJECT MERIDIAN</h1>
        <p>{connected ? 'Syncing Loro CRDT galaxy state...' : 'Connecting to Rust server (ws://127.0.0.1:3001/ws)...'}</p>
      </div>
    );
  }

  const fmtRate = (v: number) => `${v >= 0 ? '+' : ''}${v.toFixed(1)}`;
  const ownedPlanets = galaxy.planets.filter((p) => p.owner_id === PLAYER_EMPIRE_ID);

  // Stellaris Opening Flow Progress (1. Homeworld -> 2. Tech Tree -> 3. Exploration)
  const homePlanet = ownedPlanets[0];
  const step1PlanetDone =
    (homePlanet && (homePlanet.build_queue.length > 0 || Object.values(homePlanet.districts).reduce((a, b) => a + (b ?? 0), 0) > 7)) ||
    ownedPlanets.length > 1;
  const step2TechDone =
    player.active_astro !== null ||
    player.active_ind !== null ||
    player.active_soc !== null ||
    player.unlocked_techs.length > 0;
  const surveyedCount = Math.max(0, player.surveyed_systems.length - 1);
  const step3ExploreDone = surveyedCount >= 2;
  const openingComplete = step1PlanetDone && step2TechDone && step3ExploreDone;
  const selectedIsExplored =
    selectedSystem ? player.explored_systems.includes(selectedSystem.id) : false;
  const unresolvedAnomalies = player.anomalies.filter((a) => !a.resolved);
  const activeAnomaly =
    unresolvedAnomalies.find((a) => a.id === openAnomalyId) ?? null;
  const unresolvedChapters = player.story_chapters.filter((c) => !c.resolved);
  const activeChapter =
    unresolvedChapters.find((c) => c.id !== dismissedChapterId) ?? null;
  const claimableQuests = player.quests.filter((q) => q.completed && !q.claimed).length;

  return (
    <div className="app-shell">
      {/* Top Resource & Clock HUD */}
      <header className="top-bar">
        <div className="brand">
          <img src={player.portrait} alt={player.name} className="portrait-xs" />
          <span className="brand-title">{player.name}</span>
          {player.ascension !== 'None' && (
            <span className="badge-ascension">
              ✦ {player.ascension} T{player.ascension_tier}
            </span>
          )}
        </div>

        <div className="resource-strip">
          <div className="res-pill">
            ⚡ {Math.floor(player.resources.energy)} <span>{fmtRate(player.net_income.energy)}</span>
          </div>
          <div className="res-pill">
            ⛏ {Math.floor(player.resources.minerals)}{' '}
            <span>{fmtRate(player.net_income.minerals)}</span>
          </div>
          <div className="res-pill">
            🌿 {Math.floor(player.resources.organics)}{' '}
            <span>{fmtRate(player.net_income.organics)}</span>
          </div>
          <div className="res-pill accent-amber">
            ⚙ {Math.floor(player.resources.alloys)} <span>{fmtRate(player.net_income.alloys)}</span>
          </div>
          <div className="res-pill accent-cyan">
            🔬 <span>{fmtRate(player.net_income.research)}/t</span>
          </div>
          <div className="res-pill accent-purple">
            ✦ {Math.floor(player.resources.unity)} <span>{fmtRate(player.net_income.unity)}</span>
          </div>
          <div className="res-pill accent-purple">
            ◆ {player.resources.exotics.toFixed(1)}{' '}
            <span>{fmtRate(player.net_income.exotics)}</span>
          </div>
          <div
            className="res-pill"
            title="Empire Size vs Admin Cap (Vassals add 0 sprawl; Orbitals & Hub Minds add half sprawl)"
            style={{
              borderColor: player.sprawl_penalty_pct > 0 ? '#f43f5e' : undefined,
            }}
          >
            🏛️ {player.empire_size}/{player.admin_cap}
            {player.sprawl_penalty_pct > 0 && (
              <span className="rose">+{Math.round(player.sprawl_penalty_pct)}%</span>
            )}
          </div>
        </div>

        <div className="clock-controls">
          <span className="tick-label">Day {galaxy.tick}</span>
          <button
            className={galaxy.paused ? 'btn-warn' : 'btn-secondary'}
            onClick={() => sendCommand({ SetPaused: !galaxy.paused })}
          >
            {galaxy.paused ? '▶ Resume' : '⏸ Pause'}
          </button>
          {[1, 2, 4].map((spd) => (
            <button
              key={spd}
              className={galaxy.speed === spd ? 'btn-active' : 'btn-secondary'}
              onClick={() => sendCommand({ SetSpeed: spd })}
            >
              {spd}x
            </button>
          ))}
          {crdt && (
            <span className="crdt-badge" title="Loro CRDT ops & last binary delta">
              CRDT {crdt.op_count} ops · {crdt.last_delta_bytes}B Δ
            </span>
          )}
          <button className="btn-ghost" onClick={() => send({ type: 'ResetGame' })}>
            ↺ Reset
          </button>
        </div>
      </header>

      {errorBanner && <div className="error-toast">{errorBanner}</div>}

      {unresolvedChapters.length > 0 && !activeChapter && (
        <div className="story-alert-bar">
          <span>
            📖 <strong>{unresolvedChapters[0].title}</strong> awaits your decision.
          </span>
          <button
            className="btn-primary"
            onClick={() => setDismissedChapterId(null)}
          >
            Read Chapter
          </button>
        </div>
      )}

      {unresolvedAnomalies.length > 0 && (
        <div className="anomaly-alert-bar">
          <span>
            🔭 <strong>{unresolvedAnomalies.length} Orbital Anomaly</strong> discovered in{' '}
            <strong>{unresolvedAnomalies[0].system_name}</strong>: {unresolvedAnomalies[0].title}
          </span>
          <button
            className="btn-primary"
            onClick={() => setOpenAnomalyId(unresolvedAnomalies[0].id)}
          >
            Inspect Anomaly
          </button>
        </div>
      )}

      {galaxy.active_battles.length > 0 && (
        <div className="battle-alert-bar">
          <span>
            ⚔️ Active Tactical Battle in <strong>{galaxy.active_battles[0].system_name}</strong>!
          </span>
          <button
            className="btn-primary"
            onClick={() => setShowBattleId(galaxy.active_battles[0].id)}
          >
            Command Tactical Grid
          </button>
        </div>
      )}

      <main className="main-grid">
        <section className="map-pane" style={{ position: 'relative' }}>
          {/* Floating Environment Camera Breadcrumb Bar */}
          <div
            style={{
              position: 'absolute',
              top: 10,
              left: 12,
              zIndex: 10,
              display: 'flex',
              gap: 6,
              alignItems: 'center',
              background: 'rgba(8, 13, 26, 0.84)',
              border: '1px solid rgba(56, 189, 248, 0.35)',
              borderRadius: 8,
              padding: '4px 8px',
              fontSize: 12,
            }}
          >
            <button
              className={viewMode === 'galaxy' ? 'btn-primary' : 'btn-ghost'}
              onClick={() => setViewMode('galaxy')}
            >
              🌌 Galaxy
            </button>
            {selectedSystem && (
              <>
                <span className="muted">›</span>
                <button
                  className={viewMode === 'system' ? 'btn-primary' : 'btn-ghost'}
                  onClick={() => setViewMode('system')}
                >
                  ☀️ {selectedSystem.name}
                </button>
              </>
            )}
            {viewMode === 'planet' && selectedPlanet && (
              <>
                <span className="muted">›</span>
                <span style={{ color: '#7dd3fc', fontWeight: 700, padding: '0 4px' }}>
                  {selectedPlanet.is_orbital ? '⭕' : '🌍'} {selectedPlanet.name}
                </span>
              </>
            )}
            {viewMode === 'galaxy' && selectedSystem && (
              <button
                className="btn-secondary"
                style={{ marginLeft: 4 }}
                onClick={() => setViewMode('system')}
              >
                🔭 Enter System
              </button>
            )}
            <button
              className="btn-ghost"
              style={{ marginLeft: 4 }}
              onClick={() => setShowArtGallery(true)}
            >
              🎨 Art
            </button>
          </div>

          {viewMode === 'galaxy' && (
            <GalaxyMap
              galaxy={galaxy}
              selectedSystemId={selectedSystemId}
              selectedFleetId={selectedFleetId}
              onSelectSystem={handleSelectSystem}
              onEnterSystem={(sys) => {
                setSelectedSystemId(sys.id);
                setTab('system');
                setViewMode('system');
              }}
            />
          )}

          {viewMode === 'system' && selectedSystem && (
            <SystemView
              galaxy={galaxy}
              system={selectedSystem}
              selectedFleetId={selectedFleetId}
              onBackToGalaxy={() => setViewMode('galaxy')}
              onJumpSystem={(sys) => {
                setSelectedSystemId(sys.id);
                setTab('system');
              }}
              onEnterPlanet={(pl) => {
                setSelectedPlanetId(pl.id);
                setViewMode('planet');
              }}
              onSelectFleet={(fid) => setSelectedFleetId(fid)}
            />
          )}

          {viewMode === 'planet' && selectedSystem && selectedPlanet && (
            <PlanetView
              galaxy={galaxy}
              system={selectedSystem}
              planet={selectedPlanet}
              playerEmpireId={PLAYER_EMPIRE_ID}
              onBackToSystem={() => setViewMode('system')}
              onBackToGalaxy={() => setViewMode('galaxy')}
              onQueueDistrict={(planetId, district) =>
                sendCommand({
                  QueueDistrict: { empire_id: PLAYER_EMPIRE_ID, planet_id: planetId, district },
                })
              }
              onColonize={(planetId) =>
                sendCommand({
                  ColonizePlanet: { empire_id: PLAYER_EMPIRE_ID, planet_id: planetId },
                })
              }
              onCommissionMind={(planetId) =>
                sendCommand({
                  CommissionMind: { empire_id: PLAYER_EMPIRE_ID, planet_id: planetId },
                })
              }
              onRepairPlanet={(planetId) =>
                sendCommand({
                  RepairPlanet: { empire_id: PLAYER_EMPIRE_ID, planet_id: planetId },
                })
              }
            />
          )}
        </section>

        {showArtGallery && <ArtGalleryModal onClose={() => setShowArtGallery(false)} />}

        <aside className="side-pane">
          <nav className="tabs tabs-6">
            {(
              [
                ['planets', 'Planets'],
                ['tech', 'Tech'],
                ['quests', claimableQuests > 0 ? `Quests (${claimableQuests})` : 'Quests'],
                ['system', 'System'],
                ['diplomacy', 'Diplo'],
                ['digest', 'Chronicle'],
              ] as [Tab, string][]
            ).map(([k, label]) => (
              <button
                key={k}
                className={tab === k ? 'tab-btn active' : 'tab-btn'}
                onClick={() => setTab(k)}
              >
                {label}
              </button>
            ))}
          </nav>

          <div className="tab-content">
            {!openingComplete && (
              <div className="card" style={{ marginBottom: 10, borderColor: 'rgba(56,189,248,0.5)' }}>
                <h4 style={{ marginBottom: 6 }}>🧭 Opening Directives</h4>
                <div className="panel-stack" style={{ gap: 4, fontSize: 12 }}>
                  <div
                    style={{ cursor: 'pointer', opacity: step1PlanetDone ? 0.65 : 1 }}
                    onClick={() => setTab('planets')}
                  >
                    {step1PlanetDone ? '✅' : '1️⃣'} <strong>Homeworld</strong>: Queue a district on
                    Terra Nova
                  </div>
                  <div
                    style={{ cursor: 'pointer', opacity: step2TechDone ? 0.65 : 1 }}
                    onClick={() => setTab('tech')}
                  >
                    {step2TechDone ? '✅' : '2️⃣'} <strong>Tech Tree</strong>: Choose your opening
                    research
                  </div>
                  <div
                    style={{ cursor: 'pointer', opacity: step3ExploreDone ? 0.65 : 1 }}
                    onClick={() => setTab('system')}
                  >
                    {step3ExploreDone ? '✅' : '3️⃣'} <strong>Explore</strong>: Click{' '}
                    <em>? Uncharted</em> stars on the map to survey ({surveyedCount}/2)
                  </div>
                </div>
              </div>
            )}

            {tab === 'system' && selectedSystem && (
              <div className="panel-stack">
                <div className="card">
                  <h3>{selectedIsExplored ? selectedSystem.name : 'Uncharted Star System'}</h3>
                  {!selectedIsExplored ? (
                    <p className="muted small">
                      Unexplored space. Select your <strong>1st Terran Survey Wing</strong> and
                      click this star on the galaxy map to survey its star class, planets, moons,
                      and orbital mechanics.
                    </p>
                  ) : (
                    <>
                      <p className="muted small">
                        Owner:{' '}
                        {selectedSystem.owner_id
                          ? galaxy.empires.find((e) => e.id === selectedSystem.owner_id)?.name
                          : 'Unclaimed Frontier'}
                        {selectedSystem.has_exotics ? ' · ◆ Exotic Deposit' : ''}
                      </p>
                      <p className="muted small">
                        Star: <strong>{selectedSystem.layout.star_class}</strong> · Zone:{' '}
                        <strong>{selectedSystem.zone}</strong> · Starbase:{' '}
                        <strong>{selectedSystem.starbase}</strong>
                      </p>
                      <p className="muted small">
                        {selectedSystem.layout.num_rings} Orbits (Drift:{' '}
                        {selectedSystem.layout.ring_drifts.map((d) => `+${d}`).join('/')})
                      </p>
                      {selectedSystem.owner_id === PLAYER_EMPIRE_ID &&
                        selectedSystem.starbase !== 'CitadelBastion' && (
                          <div style={{ margin: '6px 0' }}>
                            <button
                              className="btn-secondary"
                              onClick={() =>
                                sendCommand({
                                  UpgradeStarbase: {
                                    empire_id: PLAYER_EMPIRE_ID,
                                    system_id: selectedSystem.id,
                                  },
                                })
                              }
                            >
                              🛡️ Upgrade Starbase (
                              {selectedSystem.starbase === 'Starport'
                                ? 'Citadel Bastion · 90⚙'
                                : 'Starport · 50⚙'}
                              )
                            </button>
                          </div>
                        )}
                      <div className="muted small" style={{ marginTop: 4 }}>
                        {selectedSystem.layout.bodies.map((b, i) => (
                          <div key={i}>
                            • <strong>{b.name}</strong> ({b.kind}, Ring {b.ring + 1}, {b.moons}{' '}
                            {b.moons === 1 ? 'moon' : 'moons'})
                          </div>
                        ))}
                      </div>
                    </>
                  )}
                </div>

                <div className="card">
                  <h4>Stationed Fleets</h4>
                  {galaxy.fleets
                    .filter((f) => f.system_id === selectedSystem.id)
                    .map((fleet) => {
                      const isMine = fleet.owner_id === PLAYER_EMPIRE_ID;
                      return (
                        <div
                          key={fleet.id}
                          className={`fleet-row ${selectedFleetId === fleet.id ? 'selected' : ''}`}
                        >
                          <div>
                            <strong>{fleet.name}</strong> ({fleet.units.length} ships)
                            <div className="muted small">{fleet.units.join(', ')}</div>
                          </div>
                          {isMine && (
                            <div className="row-actions">
                              <button
                                className="btn-secondary"
                                onClick={() =>
                                  setSelectedFleetId(
                                    selectedFleetId === fleet.id ? null : fleet.id,
                                  )
                                }
                              >
                                {selectedFleetId === fleet.id ? 'Selected' : 'Select'}
                              </button>
                              <select
                                value={fleet.doctrine}
                                onChange={(e) =>
                                  sendCommand({
                                    SetFleetDoctrine: {
                                      empire_id: PLAYER_EMPIRE_ID,
                                      fleet_id: fleet.id,
                                      doctrine: e.target.value,
                                    },
                                  })
                                }
                              >
                                <option value="Aggressive">Aggressive</option>
                                <option value="Defensive">Defensive</option>
                                <option value="HitAndRun">Hit & Run</option>
                              </select>
                            </div>
                          )}
                        </div>
                      );
                    })}
                </div>

                {selectedIsExplored && selectedSystem.planet_ids.length > 0 && (
                  <div className="card">
                    <h4>Planetary Operations</h4>
                    {selectedSystem.planet_ids.map((pid) => {
                      const p = galaxy.planets.find((pl) => pl.id === pid);
                      if (!p) return null;
                      if (p.owner_id === PLAYER_EMPIRE_ID) {
                        return (
                          <div key={pid} className="ship-buttons">
                            {(
                              [
                                ['Corvette', '25⚙'],
                                ['Cruiser', '45⚙'],
                                ['Artillery', '40⚙ (T1)'],
                                ['Carrier', '60⚙ (T2)'],
                                ['Dreadnought', '90⚙ 4◆ (T4)'],
                                ['GSV', '110⚙ 6◆ (T4)'],
                              ] as [UnitClass, string][]
                            ).map(([cls, cost]) => (
                              <button
                                key={cls}
                                className="btn-secondary"
                                onClick={() =>
                                  sendCommand({
                                    BuildShip: {
                                      empire_id: PLAYER_EMPIRE_ID,
                                      planet_id: pid,
                                      class: cls,
                                    },
                                  })
                                }
                              >
                                + {cls} ({cost})
                              </button>
                            ))}
                          </div>
                        );
                      }
                      if (p.owner_id === null) {
                        return (
                          <div key={pid} className="invasion-box" style={{ marginBottom: 8 }}>
                            <p className="muted small">
                              <strong>{p.name}</strong> — Unclaimed World ({p.traits.join(' · ')})
                            </p>
                            <button
                              className="btn-primary"
                              onClick={() =>
                                sendCommand({
                                  ColonizePlanet: {
                                    empire_id: PLAYER_EMPIRE_ID,
                                    planet_id: pid,
                                  },
                                })
                              }
                            >
                              🌍 Colonize World (50⛏ 30⚡)
                            </button>
                          </div>
                        );
                      }
                      if (p.owner_id !== null) {
                        return (
                          <div key={pid} className="invasion-box">
                            <p className="muted small">
                              <strong>{p.name}</strong> — Enemy Fortress World (Choose Drop Loadout)
                            </p>
                            <div className="diplo-actions">
                              {(
                                [
                                  ['CombinedArms', '🏔️ Combined Arms'],
                                  ['SiegeBreaker', '💥 Siege Breaker (High Dmg)'],
                                  ['SurgicalStrike', '🎯 Surgical Strike (Low Devastation)'],
                                ] as [InvasionDoctrine, string][]
                              ).map(([loadout, label]) => (
                                <button
                                  key={loadout}
                                  className="btn-warn"
                                  onClick={() =>
                                    sendCommand({
                                      InvadePlanet: {
                                        empire_id: PLAYER_EMPIRE_ID,
                                        planet_id: pid,
                                        loadout,
                                      },
                                    })
                                  }
                                >
                                  {label}
                                </button>
                              ))}
                            </div>
                          </div>
                        );
                      }
                      return null;
                    })}
                  </div>
                )}

                {selectedIsExplored && selectedSystem.owner_id === PLAYER_EMPIRE_ID && (
                  <div className="card">
                    <h4>Megastructures (The Culture)</h4>
                    <p className="muted small">
                      Construct a ring-band <strong>Orbital Habitat</strong> (14 districts, immune
                      to ground devastation). Requires Orbital Relays or Voidborn Ascension.
                    </p>
                    <button
                      className="btn-accent"
                      onClick={() =>
                        sendCommand({
                          ConstructOrbital: {
                            empire_id: PLAYER_EMPIRE_ID,
                            system_id: selectedSystem.id,
                          },
                        })
                      }
                    >
                      ⭕ Construct Orbital (90⚙ 60⛏ 3◆)
                    </button>
                  </div>
                )}
              </div>
            )}

            {tab === 'planets' && (
              <div className="panel-stack">
                {ownedPlanets.map((p) => (
                  <div key={p.id} className="card">
                    <div className="card-row">
                      <h3>
                        {p.is_orbital ? '⭕ ' : ''}
                        {p.name}
                      </h3>
                      <div style={{ display: 'flex', gap: 6, alignItems: 'center' }}>
                        <button
                          className="btn-ghost"
                          onClick={() => {
                            setSelectedSystemId(p.system_id);
                            setSelectedPlanetId(p.id);
                            setViewMode('planet');
                          }}
                        >
                          🌍 Surface
                        </button>
                        <select
                          value={p.governor}
                          onChange={(e) =>
                            sendCommand({
                              SetGovernor: {
                                empire_id: PLAYER_EMPIRE_ID,
                                planet_id: p.id,
                                policy: e.target.value as GovernorPolicy,
                              },
                            })
                          }
                        >
                          <option value="Balanced">Governor: Balanced</option>
                          <option value="ForgeWorld">Governor: Forge World</option>
                          <option value="ResearchSpire">Governor: Research Spire</option>
                          <option value="Extraction">Governor: Extraction</option>
                          <option value="Manual">Governor: Manual</option>
                        </select>
                      </div>
                    </div>
                    <p className="muted small">
                      👥 Pop {p.population.toFixed(1)} · ⚖️ Stability {Math.round(p.stability)}% ·{' '}
                      {p.supply_connected ? (
                        <span className="cyan">🔗 Supply OK</span>
                      ) : (
                        <span className="rose">🚫 BLOCKADED (-35%)</span>
                      )}
                    </p>
                    <p className="muted small">Traits: {p.traits.join(' · ')}</p>
                    {p.mind_name ? (
                      <p className="cyan small" style={{ margin: '4px 0' }}>
                        🧠 Hub Mind: <strong>{p.mind_name}</strong> ({p.mind_trait})
                      </p>
                    ) : (
                      <div style={{ margin: '6px 0' }}>
                        <button
                          className="btn-accent"
                          onClick={() =>
                            sendCommand({
                              CommissionMind: { empire_id: PLAYER_EMPIRE_ID, planet_id: p.id },
                            })
                          }
                        >
                          🧠 Commission Hub Mind (40✦ 2◆)
                        </button>
                      </div>
                    )}
                    {p.devastation > 0.5 && (
                      <div className="card-row" style={{ marginBottom: 6 }}>
                        <span className="rose small">
                          🔥 Devastation {Math.round(p.devastation)}% (-
                          {Math.round(p.devastation * 0.75)}% Output)
                        </span>
                        <button
                          className="btn-secondary"
                          onClick={() =>
                            sendCommand({
                              RepairPlanet: { empire_id: PLAYER_EMPIRE_ID, planet_id: p.id },
                            })
                          }
                        >
                          🔧 Repair (-25% · 30⛏)
                        </button>
                      </div>
                    )}
                    <div className="district-grid">
                      {(
                        [
                          'Generator',
                          'Mining',
                          'Agriculture',
                          'Foundry',
                          'ResearchSpire',
                          'Habitation',
                        ] as DistrictType[]
                      ).map((dt) => (
                        <button
                          key={dt}
                          className="district-btn"
                          onClick={() =>
                            sendCommand({
                              QueueDistrict: {
                                empire_id: PLAYER_EMPIRE_ID,
                                planet_id: p.id,
                                district: dt,
                              },
                            })
                          }
                        >
                          <span>{dt}</span>
                          <strong>{p.districts[dt] ?? 0}</strong>
                        </button>
                      ))}
                    </div>
                    {p.build_queue.length > 0 && (
                      <p className="muted small">
                        Districts: {p.build_queue.join(' → ')} (progress {p.build_progress})
                      </p>
                    )}
                    {p.ship_queue && p.ship_queue.length > 0 && (
                      <p className="cyan small">
                        🚀 Shipyard: {p.ship_queue[0].class} ({p.ship_queue[0].ticks_remaining}d
                        left)
                        {p.ship_queue.length > 1 ? ` +${p.ship_queue.length - 1} queued` : ''}
                      </p>
                    )}
                  </div>
                ))}
              </div>
            )}

            {tab === 'tech' && (
              <div className="panel-stack">
                <div className="card">
                  <h3>Ascension Path (3 Tiers)</h3>
                  {player.ascension !== 'None' ? (
                    <div className="panel-stack">
                      <p className="cyan" style={{ margin: 0 }}>
                        ✦ <strong>{player.ascension}</strong> — Tier {player.ascension_tier} / 3
                      </p>
                      {player.ascension_tier < 3 && (
                        <button
                          className="btn-accent"
                          onClick={() =>
                            sendCommand({
                              AdvanceAscensionTier: { empire_id: PLAYER_EMPIRE_ID },
                            })
                          }
                        >
                          ✦ Ascend to Tier {player.ascension_tier + 1} (
                          {player.ascension_tier === 1 ? '120✦' : '200✦ + 8◆'})
                        </button>
                      )}
                    </div>
                  ) : (
                    <>
                      <p className="muted small">
                        Requires Ascension Theory tech or 120 Unity (current:{' '}
                        {Math.floor(player.resources.unity)}). Unlocks Ground Specialists +
                        Tactical Power!
                      </p>
                      <div className="ascension-grid">
                        {(['Psionic', 'Synthetic', 'BioMastery', 'Voidborn'] as AscensionPath[]).map(
                          (path) => (
                            <button
                              key={path}
                              className="btn-accent"
                              onClick={() =>
                                sendCommand({
                                  ChooseAscension: { empire_id: PLAYER_EMPIRE_ID, path },
                                })
                              }
                            >
                              ✦ {path}
                            </button>
                          ),
                        )}
                      </div>
                    </>
                  )}
                </div>

                <div className="card">
                  <h4>3 Parallel Research Slots ({player.unlocked_techs.length}/90 Techs)</h4>
                  <p className="muted small" style={{ marginTop: 0 }}>
                    Sprawl Cost Multiplier:{' '}
                    <strong>{(1 + player.sprawl_penalty_pct / 100).toFixed(2)}×</strong> (Size{' '}
                    {player.empire_size}/{player.admin_cap})
                  </p>
                  <div className="row-actions" style={{ marginBottom: 8 }}>
                    {(['Astrophysics', 'Industry', 'Society'] as const).map((dom) => {
                      const activeId =
                        dom === 'Astrophysics'
                          ? player.active_astro
                          : dom === 'Industry'
                            ? player.active_ind
                            : player.active_soc;
                      return (
                        <button
                          key={dom}
                          className={techDomainTab === dom ? 'btn-primary' : 'btn-secondary'}
                          onClick={() => setTechDomainTab(dom)}
                        >
                          {dom} {activeId ? '●' : '○'}
                        </button>
                      );
                    })}
                  </div>
                  {techTree
                    .filter((t) => t.domain === techDomainTab)
                    .map((t) => {
                      const done = player.unlocked_techs.includes(t.id);
                      const activeId =
                        t.domain === 'Astrophysics'
                          ? player.active_astro
                          : t.domain === 'Industry'
                            ? player.active_ind
                            : player.active_soc;
                      const prog =
                        t.domain === 'Astrophysics'
                          ? player.progress_astro
                          : t.domain === 'Industry'
                            ? player.progress_ind
                            : player.progress_soc;
                      const active = activeId === t.id;
                      const effCost = Math.round(t.cost * (1 + player.sprawl_penalty_pct / 100));
                      const prereqsMet = t.prereqs.every((pr) =>
                        player.unlocked_techs.includes(pr),
                      );
                      return (
                        <div
                          key={t.id}
                          className={`tech-item ${done ? 'done' : active ? 'active' : ''}`}
                          style={
                            t.is_rare && !done
                              ? { borderColor: 'rgba(168, 85, 247, 0.7)' }
                              : undefined
                          }
                        >
                          <div>
                            <span className="status-pill" style={{ marginRight: 6 }}>
                              T{t.tier}
                            </span>
                            {t.is_rare && (
                              <span
                                className="status-pill"
                                style={{
                                  marginRight: 6,
                                  background: '#581c87',
                                  color: '#e9d5ff',
                                }}
                              >
                                ✦ RARE
                              </span>
                            )}
                            <strong>{t.name}</strong>{' '}
                            <span className="muted small">({effCost} 🔬)</span>
                            <div className="muted small">{t.summary}</div>
                            {t.prereqs.length > 0 && !done && (
                              <div className="muted small">Req: {t.prereqs.join(', ')}</div>
                            )}
                          </div>
                          {!done && (
                            <button
                              className="btn-secondary"
                              disabled={!prereqsMet || active}
                              onClick={() =>
                                sendCommand({
                                  SelectTech: { empire_id: PLAYER_EMPIRE_ID, tech_id: t.id },
                                })
                              }
                            >
                              {active
                                ? `${Math.min(99, Math.floor((prog / effCost) * 100))}%`
                                : 'Research'}
                            </button>
                          )}
                        </div>
                      );
                    })}
                </div>
              </div>
            )}

            {tab === 'quests' && (
              <div className="panel-stack">
                <div className="card">
                  <h3>Empire Council &amp; Leaders</h3>
                  <div className="panel-stack" style={{ gap: 8 }}>
                    {player.leaders.map((leader) => (
                      <div key={leader.id} className="leader-row">
                        <img
                          src={leader.portrait}
                          alt={leader.name}
                          className="portrait-sm"
                        />
                        <div style={{ flex: 1 }}>
                          <div className="card-row">
                            <strong>{leader.name}</strong>
                            <span className="status-pill">Lv {leader.level}</span>
                          </div>
                          <div className="cyan small">{leader.trait_name}</div>
                          <div className="muted small">{leader.trait_desc}</div>
                        </div>
                      </div>
                    ))}
                  </div>
                </div>

                <div className="card">
                  <h3>Empire Boosts &amp; Edicts</h3>
                  <div className="panel-stack" style={{ gap: 6 }}>
                    {(
                      [
                        ['FoundryOverdrive', 'Foundry Overdrive (+35% Alloys · 18d)', '25✦'],
                        ['ResearchGrants', 'Research Grants (+35% Research · 18d)', '25✦'],
                        ['SurveyThrusters', 'Survey Thrusters (+45% Fleet Speed · 20d)', '20✦'],
                        ['EmergencyReconstruction', 'Emergency Repair (2× Recovery · 15d)', '20✦'],
                        ['PrecursorTriumph', '✦ Precursor Relic Triumph (+25% All · 20d)', '40✦'],
                      ] as [EdictKind, string, string][]
                    ).map(([kind, label, cost]) => {
                      const active = player.active_boosts.find((b) => b.kind === kind);
                      const locked =
                        kind === 'PrecursorTriumph' && !player.precursor_relic_unlocked;
                      return (
                        <div key={kind} className="tech-item">
                          <div>
                            <div style={{ fontSize: 12.5, fontWeight: 600 }}>{label}</div>
                            {active && (
                              <div className="cyan small">
                                Active: {active.ticks_remaining} days left
                              </div>
                            )}
                            {locked && (
                              <div className="muted small">Complete Precursor Quest to unlock</div>
                            )}
                          </div>
                          <button
                            className={active ? 'btn-active' : 'btn-secondary'}
                            disabled={locked}
                            onClick={() =>
                              sendCommand({
                                ActivateEdict: { empire_id: PLAYER_EMPIRE_ID, edict: kind },
                              })
                            }
                          >
                            {active ? 'Refresh' : cost}
                          </button>
                        </div>
                      );
                    })}
                  </div>
                </div>

                <div className="card">
                  <h3>Quests &amp; Narrative Chains</h3>
                  <div className="panel-stack" style={{ gap: 8 }}>
                    {player.quests.map((q) => (
                      <div
                        key={q.id}
                        className={`tech-item ${q.claimed ? 'done' : q.completed ? 'active' : ''}`}
                      >
                        <div>
                          <strong>{q.title}</strong>{' '}
                          <span className="muted small">
                            ({q.progress}/{q.target})
                          </span>
                          <div className="muted small">{q.description}</div>
                          <div className="cyan small">Reward: {q.reward_summary}</div>
                        </div>
                        {q.completed && !q.claimed && (
                          <button
                            className="btn-primary"
                            onClick={() =>
                              sendCommand({
                                ClaimQuest: { empire_id: PLAYER_EMPIRE_ID, quest_id: q.id },
                              })
                            }
                          >
                            Claim
                          </button>
                        )}
                        {q.claimed && <span className="status-pill">Done</span>}
                      </div>
                    ))}
                  </div>
                </div>
              </div>
            )}

            {tab === 'diplomacy' && (() => {
              const curStruct = draftStructure ?? player.fleet_structure;
              const curWeap = draftWeapon ?? player.weapon_doctrine;
              const curDef = draftDefense ?? player.defense_doctrine;
              const changedCount =
                (curStruct !== player.fleet_structure ? 1 : 0) +
                (curWeap !== player.weapon_doctrine ? 1 : 0) +
                (curDef !== player.defense_doctrine ? 1 : 0);
              return (
              <div className="panel-stack">
                <div className="card" style={{ borderColor: player.doctrine_refit_ticks > 0 ? '#f43f5e' : '#38bdf8' }}>
                  <div className="card-row">
                    <h4 style={{ margin: 0 }}>⚓ Imperial Naval Doctrine</h4>
                    {player.doctrine_refit_ticks > 0 ? (
                      <span className="status-pill" style={{ background: '#7f1d1d', color: '#fecaca' }}>
                        REFITTING ({player.doctrine_refit_ticks}d · -2 Atk/-2 HP)
                      </span>
                    ) : player.doctrine_locked ? (
                      <span className="status-pill">LOCKED</span>
                    ) : (
                      <span className="status-pill" style={{ background: '#0c4a6e', color: '#7dd3fc' }}>
                        FREE OPENING COMMIT
                      </span>
                    )}
                  </div>
                  <p className="muted small" style={{ margin: '4px 0 8px' }}>
                    Commit your fleet architecture, primary weapons, and defense grid. Changing later costs{' '}
                    <strong>140 Alloys + 100 Unity + 80 Energy</strong> per pillar and incurs a{' '}
                    <strong>30–50d retooling combat penalty</strong>. Post-Ascension tech dominates all pre-ascension doctrines.
                  </p>
                  <div className="small muted">Fleet Structure</div>
                  <div className="row-actions" style={{ marginBottom: 6 }}>
                    {(['SwarmCarriers', 'LineCruisers', 'CapitalTitans'] as FleetStructure[]).map((s) => (
                      <button
                        key={s}
                        className={curStruct === s ? 'btn-primary' : 'btn-ghost'}
                        onClick={() => setDraftStructure(s)}
                      >
                        {s === 'SwarmCarriers' ? 'Swarm + Carriers' : s === 'LineCruisers' ? 'Line Cruisers' : 'Capital Titans'}
                      </button>
                    ))}
                  </div>
                  <div className="small muted">Primary Weapons</div>
                  <div className="row-actions" style={{ marginBottom: 6 }}>
                    {(['Energy', 'Missiles', 'Nanotech', 'Antimatter'] as WeaponDoctrine[]).map((w) => (
                      <button
                        key={w}
                        className={curWeap === w ? 'btn-primary' : 'btn-ghost'}
                        onClick={() => setDraftWeapon(w)}
                      >
                        {w}
                      </button>
                    ))}
                  </div>
                  <div className="small muted">Primary Defenses</div>
                  <div className="row-actions" style={{ marginBottom: 8 }}>
                    {(['Shields', 'ReactiveArmor', 'PointDefense', 'PhaseCloak'] as DefenseDoctrine[]).map((d) => (
                      <button
                        key={d}
                        className={curDef === d ? 'btn-primary' : 'btn-ghost'}
                        onClick={() => setDraftDefense(d)}
                      >
                        {d === 'ReactiveArmor' ? 'Reactive Armor' : d === 'PointDefense' ? 'Point-Defense' : d === 'PhaseCloak' ? 'Phase-Cloak' : 'Shields'}
                      </button>
                    ))}
                  </div>
                  <button
                    className="btn-primary"
                    disabled={player.doctrine_refit_ticks > 0 || (player.doctrine_locked && changedCount === 0)}
                    onClick={() => {
                      sendCommand({
                        CommitMilitaryDoctrine: {
                          empire_id: PLAYER_EMPIRE_ID,
                          structure: curStruct,
                          weapon: curWeap,
                          defense: curDef,
                        },
                      });
                      setDraftStructure(null);
                      setDraftWeapon(null);
                      setDraftDefense(null);
                    }}
                  >
                    {!player.doctrine_locked
                      ? 'Commit Opening Naval Doctrine (Free)'
                      : changedCount === 0
                        ? 'Current Doctrine Active'
                        : `Order Doctrine Refit (${140 * changedCount} Alloys · ${100 * changedCount} Unity · ${20 + 10 * changedCount}d Penalty)`}
                  </button>
                </div>

                {player.discovered_empires.length === 0 && (
                  <div className="card">
                    <h4>No Alien Civilizations Contacted Yet</h4>
                    <p className="muted small">
                      The galaxy is peaceful for now. Explore hyperlanes with your Survey Wing to
                      establish <strong>First Contact</strong>—diplomacy, alliances, subjugation,
                      and wars unlock once you meet other empires.
                    </p>
                  </div>
                )}
                {galaxy.empires
                  .filter(
                    (e) =>
                      e.id !== PLAYER_EMPIRE_ID && player.discovered_empires.includes(e.id),
                  )
                  .map((other) => {
                    const rel = galaxy.relations.find(
                      (r) =>
                        (r.empire_a === PLAYER_EMPIRE_ID && r.empire_b === other.id) ||
                        (r.empire_b === PLAYER_EMPIRE_ID && r.empire_a === other.id),
                    );
                    const state = rel?.state ?? 'Neutral';
                    const isWar = typeof state === 'object' && 'AtWar' in state;
                    const isVassal = typeof state === 'object' && 'Vassal' in state;

                    return (
                      <div key={other.id} className="card">
                        <div className="leader-row" style={{ marginBottom: 8 }}>
                          <img
                            src={other.portrait}
                            alt={other.name}
                            className="portrait-sm"
                          />
                          <div style={{ flex: 1 }}>
                            <div className="card-row">
                              <h3 style={{ color: other.color, margin: 0 }}>{other.name}</h3>
                              <span className="status-pill">
                                {isWar
                                  ? `AT WAR (${state.AtWar.goal})`
                                  : isVassal
                                    ? `VASSAL (${Math.round(state.Vassal.tribute_rate * 100)}% Tribute)`
                                    : String(state)}
                              </span>
                            </div>
                            {other.archetype !== 'Standard' ? (
                              <div className="small" style={{ color: '#facc15', marginTop: 2 }}>
                                {other.archetype === 'StagnantAscendancy'
                                  ? '🏛️ Stagnant Ascendancy (Dormant Fallen Empire)'
                                  : '🔥 AWAKENED EMPIRE — Galactic Threat'}
                              </div>
                            ) : (
                              <div className="muted small" style={{ marginTop: 2 }}>
                                Doctrine: <strong>{other.doctrine}</strong> · Opinion:{' '}
                                <strong>{rel ? rel.opinion : 0}</strong>
                                {other.research_disrupted_ticks > 0 && (
                                  <span className="cyan">
                                    {' '}
                                    · Sophon Disrupted ({other.research_disrupted_ticks}d)
                                  </span>
                                )}
                              </div>
                            )}
                            <div className="small" style={{ color: '#94a3b8', marginTop: 2 }}>
                              ⚓ Naval Intel: <strong>{other.fleet_structure}</strong> ·{' '}
                              <strong>{other.weapon_doctrine}</strong> ·{' '}
                              <strong>{other.defense_doctrine}</strong>
                              {other.ascension_tier >= 2 && (
                                <span style={{ color: '#facc15' }}> · ★ POST-ASCENSION</span>
                              )}
                            </div>
                            {isVassal && state.Vassal.overlord_id === PLAYER_EMPIRE_ID && (
                              <div className="row-actions" style={{ marginTop: 4 }}>
                                <span className="small cyan">
                                  Loyalty: {Math.round(state.Vassal.loyalty)}%
                                </span>
                                {[0.1, 0.2, 0.35].map((rate) => (
                                  <button
                                    key={rate}
                                    className="btn-ghost"
                                    onClick={() =>
                                      sendCommand({
                                        SetVassalTribute: {
                                          empire_id: PLAYER_EMPIRE_ID,
                                          target_empire_id: other.id,
                                          tribute_rate: rate,
                                        },
                                      })
                                    }
                                  >
                                    {Math.round(rate * 100)}% Tax
                                  </button>
                                ))}
                              </div>
                            )}
                          </div>
                        </div>
                        {isWar && (
                          <p className="muted small">
                            War Exhaustion — You: {Math.round(state.AtWar.exhaustion_a)}% · Them:{' '}
                            {Math.round(state.AtWar.exhaustion_b)}%
                          </p>
                        )}
                        <div className="diplo-actions">
                          {!isWar && other.archetype === 'StagnantAscendancy' && (
                            <button
                              className="btn-accent"
                              onClick={() =>
                                sendCommand({
                                  PetitionFallenEmpire: {
                                    empire_id: PLAYER_EMPIRE_ID,
                                    target_empire_id: other.id,
                                  },
                                })
                              }
                            >
                              🏛️ Petition Ancient Knowledge (60✦)
                            </button>
                          )}
                          {!isWar && other.archetype === 'Standard' && (
                            <>
                              <button
                                className="btn-secondary"
                                onClick={() =>
                                  sendCommand({
                                    FormAlliance: {
                                      empire_id: PLAYER_EMPIRE_ID,
                                      target_empire_id: other.id,
                                    },
                                  })
                                }
                              >
                                Form Alliance
                              </button>
                              <button
                                className="btn-accent"
                                onClick={() =>
                                  sendCommand({
                                    DemandSubjugation: {
                                      empire_id: PLAYER_EMPIRE_ID,
                                      target_empire_id: other.id,
                                    },
                                  })
                                }
                              >
                                Demand Vassalage
                              </button>
                            </>
                          )}
                          {!isWar && (
                            <button
                              className="btn-warn"
                              onClick={() =>
                                sendCommand({
                                  DeclareWar: {
                                    empire_id: PLAYER_EMPIRE_ID,
                                    target_empire_id: other.id,
                                    goal: 'Subjugate',
                                  },
                                })
                              }
                            >
                              {other.archetype === 'StagnantAscendancy'
                                ? '⚔️ Provoke & Awaken'
                                : 'War (Subjugate)'}
                            </button>
                          )}
                          {isWar && (
                            <>
                              <button
                                className="btn-secondary"
                                onClick={() =>
                                  sendCommand({
                                    ProposePeace: {
                                      empire_id: PLAYER_EMPIRE_ID,
                                      target_empire_id: other.id,
                                      kind: 'StatusQuo',
                                    },
                                  })
                                }
                              >
                                Peace (Status Quo)
                              </button>
                              <button
                                className="btn-primary"
                                onClick={() =>
                                  sendCommand({
                                    ProposePeace: {
                                      empire_id: PLAYER_EMPIRE_ID,
                                      target_empire_id: other.id,
                                      kind: 'EnforceDemands',
                                    },
                                  })
                                }
                              >
                                Enforce Demands
                              </button>
                            </>
                          )}
                        </div>
                        <div className="diplo-actions" style={{ marginTop: 8, paddingTop: 8, borderTop: '1px solid rgba(255,255,255,0.08)' }}>
                          {(
                            [
                              ['SabotageShields', '🕵️ SC: Sabotage Shields (40✦ 2◆)'],
                              ['SophonDisruption', '🛰️ SC: Sophon Disrupt (35✦)'],
                              ['CulturalHegemony', '🎭 SC: Cultural Hegemony (55✦)'],
                            ] as [SpecialCircumstancesOp, string][]
                          ).map(([op, label]) => (
                            <button
                              key={op}
                              className="btn-ghost"
                              onClick={() =>
                                sendCommand({
                                  RunSpecialCircumstances: {
                                    empire_id: PLAYER_EMPIRE_ID,
                                    target_empire_id: other.id,
                                    op,
                                  },
                                })
                              }
                            >
                              {label}
                            </button>
                          ))}
                        </div>
                      </div>
                    );
                  })}
              </div>
              );
            })()}

            {tab === 'digest' && (
              <div className="panel-stack">
                <div className="card chronicle-card">
                  <h3>📖 Chronicle of the Meridian</h3>
                  <div className="chronicle-list">
                    {player.chronicle.map((entry, idx) => (
                      <article key={idx} className="chronicle-entry">
                        <div className="chronicle-heading">
                          <span>Act {entry.act}</span> · {entry.heading}{' '}
                          <span className="muted">(Day {entry.tick})</span>
                        </div>
                        <p className="chronicle-prose">{entry.prose}</p>
                      </article>
                    ))}
                  </div>
                </div>
                <div className="card">
                  <h4>Empire Strategy Notes (Loro CRDT Synced)</h4>
                  <textarea
                    className="note-box"
                    rows={3}
                    placeholder="Jot down multi-day alliance plans or planet targets..."
                    value={empireNote}
                    onChange={(e) => {
                      setEmpireNote(e.target.value);
                      send({
                        type: 'SetEmpireNote',
                        empire_id: PLAYER_EMPIRE_ID,
                        note: e.target.value,
                      });
                    }}
                  />
                </div>
                <div className="card">
                  <h4>While You Were Away — Activity Digest</h4>
                  <div className="log-scroll">
                    {[...galaxy.digest].reverse().map((d, i) => (
                      <div key={i} className="log-line">
                        <span className="muted">Day {d.tick}</span> [{d.category}] {d.message}
                      </div>
                    ))}
                  </div>
                </div>
              </div>
            )}
          </div>
        </aside>
      </main>

      {activeChapter && !activeBattle && (() => {
        const actArt: Record<number, string> = {
          1: '/art/act1_gravity_well.jpg',
          2: '/art/act2_dark_forest.jpg',
          3: '/art/act3_hub_mind.jpg',
          4: '/art/act4_excession_gsv.jpg',
        };
        const plateSrc = actArt[activeChapter.act] ?? '/art/act1_gravity_well.jpg';
        return (
        <div className="tactical-overlay">
          <div className="story-modal" style={{ overflow: 'hidden', padding: 0 }}>
            <div style={{ position: 'relative', height: 210, overflow: 'hidden', borderBottom: '1px solid rgba(212, 180, 131, 0.35)' }}>
              <img
                src={plateSrc}
                alt={activeChapter.title}
                style={{ width: '100%', height: '100%', objectFit: 'cover', display: 'block' }}
              />
              <div
                style={{
                  position: 'absolute',
                  inset: 0,
                  background: 'linear-gradient(180deg, rgba(6,9,17,0.12) 0%, rgba(10,13,23,0.92) 100%)',
                }}
              />
              <div style={{ position: 'absolute', bottom: 12, left: 22, right: 22 }}>
                <div className="story-act-tag">
                  CHRONICLE OF THE MERIDIAN · ACT {activeChapter.act}
                </div>
                <h2 className="story-title" style={{ margin: '2px 0 0' }}>{activeChapter.title}</h2>
              </div>
            </div>
            <div style={{ padding: '16px 22px 22px' }}>
            <blockquote className="story-epigraph">{activeChapter.epigraph}</blockquote>
            <div className="anomaly-header">
              <img
                src={activeChapter.portrait}
                alt={activeChapter.speaker}
                className="portrait-lg"
              />
              <div>
                <div className="cyan small" style={{ marginBottom: 4 }}>
                  {activeChapter.speaker}
                </div>
                <p className="story-body">{activeChapter.body}</p>
              </div>
            </div>
            <div className="anomaly-choices">
              {activeChapter.choices.map((c) => (
                <button
                  key={c.id}
                  className="story-choice-btn"
                  onClick={() => {
                    sendCommand({
                      ResolveStoryChapter: {
                        empire_id: PLAYER_EMPIRE_ID,
                        chapter_id: activeChapter.id,
                        choice_id: c.id,
                      },
                    });
                    setDismissedChapterId(null);
                  }}
                >
                  <div>
                    <strong>{c.label}</strong>
                    <div className="muted small" style={{ fontStyle: 'italic', marginTop: 2 }}>
                      {c.flavor}
                    </div>
                  </div>
                  <span className="cyan small" style={{ textAlign: 'right', minWidth: 150 }}>
                    {c.effect_summary}
                  </span>
                </button>
              ))}
            </div>
            <div style={{ textAlign: 'right', marginTop: 10 }}>
              <button
                className="btn-ghost"
                onClick={() => setDismissedChapterId(activeChapter.id)}
              >
                Read Later
              </button>
            </div>
            </div>
          </div>
        </div>
        );
      })()}

      {activeAnomaly && (
        <div className="tactical-overlay">
          <div className="anomaly-modal">
            <div className="anomaly-header">
              <img
                src={activeAnomaly.portrait}
                alt="Chief Scientist"
                className="portrait-lg"
              />
              <div>
                <div className="cyan small">ORBITAL ANOMALY · {activeAnomaly.system_name}</div>
                <h2 style={{ margin: '4px 0 8px 0' }}>{activeAnomaly.title}</h2>
                <p className="muted" style={{ margin: 0, lineHeight: 1.5 }}>
                  {activeAnomaly.description}
                </p>
              </div>
            </div>
            <div className="anomaly-choices">
              {activeAnomaly.choices.map((c) => (
                <button
                  key={c.id}
                  className="anomaly-choice-btn"
                  onClick={() => {
                    sendCommand({
                      ResolveAnomaly: {
                        empire_id: PLAYER_EMPIRE_ID,
                        anomaly_id: activeAnomaly.id,
                        choice_id: c.id,
                      },
                    });
                    setOpenAnomalyId(null);
                  }}
                >
                  <strong>{c.label}</strong>
                  <span className="cyan small">{c.reward_summary}</span>
                </button>
              ))}
            </div>
            <div style={{ textAlign: 'right', marginTop: 10 }}>
              <button className="btn-ghost" onClick={() => setOpenAnomalyId(null)}>
                Decide Later
              </button>
            </div>
          </div>
        </div>
      )}

      {activeBattle && (
        <TacticalView
          battle={activeBattle}
          playerEmpireId={PLAYER_EMPIRE_ID}
          preview={actionPreview}
          reachableTiles={reachableTiles}
          onRequestReachable={(unitId) =>
            send({
              type: 'GetReachable',
              battle_id: activeBattle.id,
              unit_id: unitId,
            })
          }
          onAction={(action) =>
            sendCommand({
              TacticalMove: {
                empire_id: PLAYER_EMPIRE_ID,
                battle_id: activeBattle.id,
                action,
              },
            })
          }
          onPreview={(action) =>
            send({
              type: 'PreviewAction',
              battle_id: activeBattle.id,
              action,
            })
          }
          onAutoResolve={() =>
            sendCommand({
              AutoResolveBattle: {
                empire_id: PLAYER_EMPIRE_ID,
                battle_id: activeBattle.id,
              },
            })
          }
        />
      )}
    </div>
  );
};
