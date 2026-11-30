import React, { useEffect, useState } from 'react';

interface Props {
  onClose: () => void;
}

interface PortraitArt {
  id: string;
  title: string;
  subtitle: string;
  faction: string;
  color: string;
  src: string;
  lore: string;
}

const PORTRAITS: PortraitArt[] = [
  {
    id: 'terran_director',
    title: 'Director Elena Vance',
    subtitle: 'Head of State · Terran Directorate',
    faction: 'Terran Directorate',
    color: '#38bdf8',
    src: '/portraits/terran_director.jpg',
    lore: 'Architect of the Meridian Initiative. Balances tall research efficiency against the looming threats of the Middle and Outer Beyond.',
  },
  {
    id: 'chief_scientist',
    title: 'Dr. Aris Thorne',
    subtitle: 'Chief Scientist · Astrophysics & Ascension',
    faction: 'Terran Directorate',
    color: '#38bdf8',
    src: '/portraits/chief_scientist.jpg',
    lore: 'Leads the three parallel research directorates across Astrophysics, Industry, and Society — deciphering Precursor clues toward the Meridian Vault.',
  },
  {
    id: 'high_admiral',
    title: 'High Admiral Marcus Cole',
    subtitle: 'Fleet Commander · Naval Doctrine & Orbital Ops',
    faction: 'Terran Directorate',
    color: '#38bdf8',
    src: '/portraits/high_admiral.jpg',
    lore: 'Veteran of low-orbit Δv burn warfare and planetary shield-breach invasions. Oversees the Directorate’s committed Fleet Structure, Weapons, and Defenses.',
  },
  {
    id: 'vaelor_warlord',
    title: 'Warlord Kaelen Vaelor',
    subtitle: 'Idiran Crusader · Capital Titans & Antimatter',
    faction: 'Vaelor Hegemony',
    color: '#f43f5e',
    src: '/portraits/vaelor_warlord.jpg',
    lore: 'Commands Dreadnought-heavy Capital Titan formations armed with Antimatter warheads and Reactive Armor. Respects only overwhelming orbital strength.',
  },
  {
    id: 'aurelian_archon',
    title: 'Archon Seraphina',
    subtitle: 'Azad Stratocracy · Swarm Carriers & Energy',
    faction: 'Aurelian Concord',
    color: '#a855f7',
    src: '/portraits/aurelian_archon.jpg',
    lore: 'Master of agile Corvette-Carrier swarms, directed-energy beams, and Special Circumstances espionage. Plays diplomacy like a grand board game.',
  },
  {
    id: 'fallen_keeper',
    title: 'The Archivist of Echelon',
    subtitle: 'Stagnant Ascendancy · Post-Ascension Supremacy',
    faction: 'Echelon Keepers',
    color: '#eab308',
    src: '/portraits/fallen_keeper.jpg',
    lore: 'Ancient custodian of Post-Ascension Gridfire, Culture GSV hulls, and Phase-Cloak fields. Dormant until provoked—or until younger species unlock the Meridian Vault.',
  },
];

const WORLD_VISTAS: PortraitArt[] = [
  {
    id: 'terrestrial_vista',
    title: 'Terrestrial Frontier Horizon',
    subtitle: 'Planetary Surface Vista · Daniel Dociu × John Harris',
    faction: 'Environment Painting',
    color: '#67c6e3',
    src: '/art/terrestrial_vista.jpg',
    lore: 'Misty coastal ridges and brutalist-classical capital spires beneath a shadowed gas giant crescent — the living canvas of habitable worlds.',
  },
  {
    id: 'orbital_vista',
    title: 'Culture Orbital Interior',
    subtitle: 'Megastructure Habitat · Mark Salwowski × John Harris',
    faction: 'Post-Ascension Habitat',
    color: '#b78bfa',
    src: '/art/orbital_vista.jpg',
    lore: 'A graceful ring-world arch rising from terraced gardens into starry obsidian skies — half the empire sprawl, post-scarcity sublime.',
  },
  {
    id: 'act1_gravity_well',
    title: 'Act I — The Gravity Well',
    subtitle: 'Chronicle Book Plate · The Expanse × Revelation Space',
    faction: 'Playable Novel',
    color: '#e2a44c',
    src: '/art/act1_gravity_well.jpg',
    lore: 'A solitary angular human survey craft igniting its amber fusion plume beside a colossal shadowed planet and weathered relay station.',
  },
  {
    id: 'act2_dark_forest',
    title: 'Act II — The Dark Forest',
    subtitle: 'Chronicle Book Plate · Stephan Martinière Lineage',
    faction: 'Playable Novel',
    color: '#e06377',
    src: '/art/act2_dark_forest.jpg',
    lore: 'A mirror-bright geometric teardrop probe gliding silently into a crimson dust cloud toward a waiting formation of conventional warships.',
  },
  {
    id: 'act3_hub_mind',
    title: 'Act III — Minds & the TechnoCore',
    subtitle: 'Chronicle Book Plate · Sam Weber × Gary Ruddell',
    faction: 'Playable Novel',
    color: '#d4b483',
    src: '/art/act3_hub_mind.jpg',
    lore: 'A serene obsidian-and-pearlescent Hub Mind monolith suspended above a brutalist-gothic cliffside citadel in chiaroscuro violet and gold light.',
  },
  {
    id: 'act4_excession_gsv',
    title: 'Act IV — The Excession & Subliming',
    subtitle: 'Chronicle Book Plate · John Harris × The Culture',
    faction: 'Playable Novel',
    color: '#facc15',
    src: '/art/act4_excession_gsv.jpg',
    lore: 'A continent-sized pearlescent Culture GSV haloed in iridescent Gridfire approaching a star-sized matte-black Excession sphere.',
  },
];

const ALL_PAINTINGS: PortraitArt[] = [...WORLD_VISTAS, ...PORTRAITS];

const STAR_ART = [
  {
    name: 'Red Dwarf',
    drift: 'Ring Drift: +2 / +1 / +0',
    gradient: 'radial-gradient(circle at 35% 35%, #ffe4e6 0%, #f43f5e 42%, #4c0519 85%, #09030a 100%)',
    note: 'Tight habitable orbits with steady prograde drift and crimson coronas.',
  },
  {
    name: 'Yellow Main Sequence',
    drift: 'Ring Drift: +2 / +1 / +1 / +0',
    gradient: 'radial-gradient(circle at 35% 35%, #fef9c3 0%, #facc15 42%, #854d0e 85%, #0c0a04 100%)',
    note: 'Balanced solar systems like Sol Prime — rich terrestrial worlds and moons.',
  },
  {
    name: 'Blue Giant',
    drift: 'Ring Drift: +3 / +2 / +1 / +0',
    gradient: 'radial-gradient(circle at 35% 35%, #e0f2fe 0%, #38bdf8 45%, #1d4ed8 85%, #040b1a 100%)',
    note: 'Blazing high-velocity inner orbits with intense telegraphed Solar Flares.',
  },
  {
    name: 'Neutron Star',
    drift: 'Ring Drift: +3 / +2 / +0',
    gradient: 'radial-gradient(circle at 50% 50%, #ffffff 0%, #c084fc 30%, #581c87 68%, #070312 100%)',
    note: 'Hyper-dense pulsar with relativistic jets and extreme inner gravity wells.',
  },
];

const UNIT_ART = [
  { name: 'Corvette', domain: 'Space · Swarm', icon: '▲', stats: '6 HP · 6 Δv · Flank Thrust (Push)', color: '#38bdf8' },
  { name: 'Cruiser', domain: 'Space · Line', icon: '◆', stats: '11 HP · 4 Δv · Aegis Guard (+2 Shield)', color: '#60a5fa' },
  { name: 'Artillery', domain: 'Space · Line', icon: '◎', stats: '6 HP · Range 2–4 · Rail Salvo (Push)', color: '#f59e0b' },
  { name: 'Carrier', domain: 'Space · Swarm', icon: '⬡', stats: '9 HP · Range 1–3 · Effector Screen (Drain Δv)', color: '#a855f7' },
  { name: 'Dreadnought', domain: 'Space · Capital', icon: '⬢', stats: '16 HP · 5 Atk · Flagship Broadside + Aura', color: '#f43f5e' },
  { name: 'Culture GSV', domain: 'Post-Ascension', icon: '✦', stats: '18 HP · 2 Δv/t · Displacer Strike + Field Aura', color: '#e879f9' },
  { name: 'Infantry', domain: 'Ground', icon: '🛡', stats: '8 HP · Entrench (+2 Shield)', color: '#4ade80' },
  { name: 'Armor', domain: 'Ground', icon: '⛨', stats: '12 HP · Breach Charge (Push & Crack)', color: '#fb923c' },
  { name: 'Siege Artillery', domain: 'Ground', icon: '✹', stats: '7 HP · Range 2–4 · Bunker Buster', color: '#facc15' },
  { name: 'Specialist', domain: 'Ground · Elite', icon: '⚡', stats: '9 HP · Precision Disrupt (Ignores Cover)', color: '#22d3ee' },
];

export const ArtGalleryModal: React.FC<Props> = ({ onClose }) => {
  const [filter, setFilter] = useState<'all' | 'vistas' | 'portraits' | 'stars' | 'units'>('all');
  const [lightboxIdx, setLightboxIdx] = useState<number | null>(null);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        if (lightboxIdx !== null) setLightboxIdx(null);
        else onClose();
      } else if (lightboxIdx !== null && e.key === 'ArrowRight') {
        setLightboxIdx((lightboxIdx + 1) % ALL_PAINTINGS.length);
      } else if (lightboxIdx !== null && e.key === 'ArrowLeft') {
        setLightboxIdx((lightboxIdx - 1 + ALL_PAINTINGS.length) % ALL_PAINTINGS.length);
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [lightboxIdx, onClose]);

  const activePortrait = lightboxIdx !== null ? ALL_PAINTINGS[lightboxIdx] : null;

  return (
    <div
      style={{
        position: 'fixed',
        inset: 0,
        zIndex: 60,
        background: 'rgba(3, 6, 15, 0.92)',
        backdropFilter: 'blur(8px)',
        display: 'flex',
        flexDirection: 'column',
        padding: 20,
        overflowY: 'auto',
      }}
    >
      <div
        style={{
          maxWidth: 1180,
          width: '100%',
          margin: '0 auto',
          display: 'flex',
          flexDirection: 'column',
          gap: 16,
        }}
      >
        {/* Header */}
        <div
          style={{
            display: 'flex',
            justifyContent: 'space-between',
            alignItems: 'center',
            flexWrap: 'wrap',
            gap: 10,
            borderBottom: '1px solid rgba(56, 189, 248, 0.25)',
            paddingBottom: 12,
          }}
        >
          <div>
            <h2 style={{ margin: 0, color: '#f8fafc' }}>🎨 Project Meridian — Art & Visual Codex</h2>
            <p className="muted small" style={{ margin: '4px 0 0' }}>
              Browse all painted character portraits, procedural star classes, and tactical ship/army iconography. Click any portrait for full-resolution view.
            </p>
          </div>
          <div style={{ display: 'flex', gap: 6, alignItems: 'center' }}>
            {(
              [
                ['all', `All Art (${ALL_PAINTINGS.length})`],
                ['vistas', `Painted Vistas (${WORLD_VISTAS.length})`],
                ['portraits', `Portraits (${PORTRAITS.length})`],
                ['stars', 'Star Classes'],
                ['units', 'Fleet & Army'],
              ] as const
            ).map(([k, label]) => (
              <button
                key={k}
                className={filter === k ? 'btn-primary' : 'btn-ghost'}
                onClick={() => setFilter(k)}
              >
                {label}
              </button>
            ))}
            <button className="btn-secondary" onClick={onClose}>
              ✕ Close
            </button>
          </div>
        </div>

        {/* Painted World Vistas & Chronicle Plates */}
        {(filter === 'all' || filter === 'vistas') && (
          <section>
            <h3 style={{ margin: '0 0 10px', color: '#d4b483' }}>Painted Worlds & Chronicle Book Plates</h3>
            <div
              style={{
                display: 'grid',
                gridTemplateColumns: 'repeat(auto-fill, minmax(340px, 1fr))',
                gap: 14,
              }}
            >
              {WORLD_VISTAS.map((art, idx) => (
                <div
                  key={art.id}
                  className="card"
                  style={{
                    cursor: 'pointer',
                    padding: 0,
                    overflow: 'hidden',
                    borderColor: `${art.color}55`,
                  }}
                  onClick={() => setLightboxIdx(idx)}
                >
                  <div style={{ position: 'relative', height: 200, overflow: 'hidden', background: '#050814' }}>
                    <img
                      src={art.src}
                      alt={art.title}
                      style={{ width: '100%', height: '100%', objectFit: 'cover', display: 'block' }}
                    />
                    <span
                      style={{
                        position: 'absolute',
                        top: 8,
                        right: 8,
                        background: 'rgba(8, 13, 26, 0.85)',
                        color: art.color,
                        border: `1px solid ${art.color}66`,
                        borderRadius: 6,
                        padding: '2px 8px',
                        fontSize: 11,
                        fontWeight: 700,
                      }}
                    >
                      {art.faction}
                    </span>
                  </div>
                  <div style={{ padding: 12 }}>
                    <div style={{ fontWeight: 700, fontSize: 15, color: '#f1e9db' }}>{art.title}</div>
                    <div className="small" style={{ color: art.color, marginBottom: 6 }}>
                      {art.subtitle}
                    </div>
                    <p className="muted small" style={{ margin: 0, lineHeight: 1.45 }}>
                      {art.lore}
                    </p>
                  </div>
                </div>
              ))}
            </div>
          </section>
        )}

        {/* Character Portraits Grid */}
        {(filter === 'all' || filter === 'portraits') && (
          <section>
            <h3 style={{ margin: '0 0 10px', color: '#7dd3fc' }}>Character & Faction Portraits</h3>
            <div
              style={{
                display: 'grid',
                gridTemplateColumns: 'repeat(auto-fill, minmax(310px, 1fr))',
                gap: 14,
              }}
            >
              {PORTRAITS.map((art, idx) => (
                <div
                  key={art.id}
                  className="card"
                  style={{
                    cursor: 'pointer',
                    padding: 0,
                    overflow: 'hidden',
                    borderColor: `${art.color}55`,
                  }}
                  onClick={() => setLightboxIdx(WORLD_VISTAS.length + idx)}
                >
                  <div style={{ position: 'relative', height: 240, overflow: 'hidden', background: '#050814' }}>
                    <img
                      src={art.src}
                      alt={art.title}
                      style={{ width: '100%', height: '100%', objectFit: 'cover', display: 'block' }}
                    />
                    <span
                      style={{
                        position: 'absolute',
                        top: 8,
                        right: 8,
                        background: 'rgba(8, 13, 26, 0.85)',
                        color: art.color,
                        border: `1px solid ${art.color}66`,
                        borderRadius: 6,
                        padding: '2px 8px',
                        fontSize: 11,
                        fontWeight: 700,
                      }}
                    >
                      {art.faction}
                    </span>
                  </div>
                  <div style={{ padding: 12 }}>
                    <div style={{ fontWeight: 700, fontSize: 15, color: '#f8fafc' }}>{art.title}</div>
                    <div className="small" style={{ color: art.color, marginBottom: 6 }}>
                      {art.subtitle}
                    </div>
                    <p className="muted small" style={{ margin: 0, lineHeight: 1.45 }}>
                      {art.lore}
                    </p>
                  </div>
                </div>
              ))}
            </div>
          </section>
        )}

        {/* Procedural Star Classes */}
        {(filter === 'all' || filter === 'stars') && (
          <section>
            <h3 style={{ margin: '8px 0 10px', color: '#facc15' }}>Procedural Star Classes</h3>
            <div
              style={{
                display: 'grid',
                gridTemplateColumns: 'repeat(auto-fill, minmax(240px, 1fr))',
                gap: 12,
              }}
            >
              {STAR_ART.map((s) => (
                <div key={s.name} className="card" style={{ display: 'flex', gap: 12, alignItems: 'center' }}>
                  <div
                    style={{
                      width: 64,
                      height: 64,
                      borderRadius: '50%',
                      flexShrink: 0,
                      background: s.gradient,
                      boxShadow: '0 0 20px rgba(56, 189, 248, 0.25)',
                    }}
                  />
                  <div>
                    <div style={{ fontWeight: 700, color: '#f8fafc' }}>{s.name}</div>
                    <div className="small cyan">{s.drift}</div>
                    <div className="muted small" style={{ marginTop: 2 }}>
                      {s.note}
                    </div>
                  </div>
                </div>
              ))}
            </div>
          </section>
        )}

        {/* Tactical Fleet & Ground Units */}
        {(filter === 'all' || filter === 'units') && (
          <section>
            <h3 style={{ margin: '8px 0 10px', color: '#c084fc' }}>Ship & Ground Unit Roster</h3>
            <div
              style={{
                display: 'grid',
                gridTemplateColumns: 'repeat(auto-fill, minmax(220px, 1fr))',
                gap: 10,
              }}
            >
              {UNIT_ART.map((u) => (
                <div key={u.name} className="card" style={{ display: 'flex', gap: 10, alignItems: 'center' }}>
                  <div
                    style={{
                      width: 42,
                      height: 42,
                      borderRadius: 10,
                      display: 'flex',
                      alignItems: 'center',
                      justifyContent: 'center',
                      fontSize: 20,
                      background: `${u.color}22`,
                      border: `1px solid ${u.color}66`,
                      color: u.color,
                      flexShrink: 0,
                    }}
                  >
                    {u.icon}
                  </div>
                  <div>
                    <div style={{ fontWeight: 700, color: '#f8fafc', fontSize: 13 }}>{u.name}</div>
                    <div className="small" style={{ color: u.color }}>
                      {u.domain}
                    </div>
                    <div className="muted small">{u.stats}</div>
                  </div>
                </div>
              ))}
            </div>
          </section>
        )}
      </div>

      {/* Full-Resolution Portrait Lightbox */}
      {activePortrait && lightboxIdx !== null && (
        <div
          onClick={() => setLightboxIdx(null)}
          style={{
            position: 'fixed',
            inset: 0,
            zIndex: 70,
            background: 'rgba(2, 4, 10, 0.94)',
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'center',
            padding: 24,
          }}
        >
          <div
            onClick={(e) => e.stopPropagation()}
            style={{
              maxWidth: 880,
              width: '100%',
              background: '#0b1224',
              border: `1px solid ${activePortrait.color}88`,
              borderRadius: 12,
              overflow: 'hidden',
              display: 'grid',
              gridTemplateColumns: 'minmax(280px, 1.25fr) 1fr',
            }}
          >
            <img
              src={activePortrait.src}
              alt={activePortrait.title}
              style={{ width: '100%', height: '100%', maxHeight: '78vh', objectFit: 'cover', display: 'block' }}
            />
            <div style={{ padding: 20, display: 'flex', flexDirection: 'column', justifyContent: 'space-between' }}>
              <div>
                <div className="small" style={{ color: activePortrait.color, fontWeight: 700 }}>
                  {activePortrait.faction}
                </div>
                <h2 style={{ margin: '4px 0 6px', color: '#f8fafc' }}>{activePortrait.title}</h2>
                <div className="muted small" style={{ marginBottom: 14 }}>
                  {activePortrait.subtitle}
                </div>
                <p style={{ color: '#cbd5e1', lineHeight: 1.6, fontSize: 14 }}>{activePortrait.lore}</p>
              </div>
              <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginTop: 18 }}>
                <button
                  className="btn-ghost"
                  onClick={() => setLightboxIdx((lightboxIdx - 1 + ALL_PAINTINGS.length) % ALL_PAINTINGS.length)}
                >
                  ← Prev
                </button>
                <span className="muted small">
                  {lightboxIdx + 1} / {ALL_PAINTINGS.length}
                </span>
                <button
                  className="btn-ghost"
                  onClick={() => setLightboxIdx((lightboxIdx + 1) % ALL_PAINTINGS.length)}
                >
                  Next →
                </button>
                <button className="btn-secondary" onClick={() => setLightboxIdx(null)}>
                  Close
                </button>
              </div>
            </div>
          </div>
        </div>
      )}
    </div>
  );
};
