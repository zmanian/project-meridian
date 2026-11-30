import React, { useEffect, useMemo, useRef, useState } from 'react';
import {
  ActionPreview,
  Pos,
  ReachableTile,
  TacticalState,
  TacticalUnit,
  Terrain,
  UnitClass,
} from '../types';

interface Props {
  battle: TacticalState;
  playerEmpireId: number;
  preview: ActionPreview | null;
  reachableTiles: ReachableTile[];
  onRequestReachable: (unitId: number) => void;
  onAction: (action: unknown) => void;
  onPreview: (action: unknown) => void;
  onAutoResolve: () => void;
}

type ActionMode = 'Move' | 'Attack' | 'Signature' | 'Ascension' | 'OrbitalBombard';

const CANVAS_SIZE = 560;

function orbitRadiiFor(numRings: number): number[] {
  if (numRings === 4) return [88, 142, 196, 250];
  return [108, 174, 240];
}

function orbitToScreen(
  sector: number,
  ring: number,
  numRings: number,
): { x: number; y: number; angle: number } {
  const cx = CANVAS_SIZE / 2;
  const cy = CANVAS_SIZE / 2;
  const angle = -((sector * Math.PI * 2) / 8) - Math.PI / 2; // CCW orbital motion
  const radii = orbitRadiiFor(numRings);
  const r = radii[ring] ?? radii[radii.length - 1];
  return { x: cx + Math.cos(angle) * r, y: cy + Math.sin(angle) * r, angle };
}

function drawShipVector(
  ctx: CanvasRenderingContext2D,
  cls: UnitClass,
  color: string,
  accent: string,
  scale = 1,
) {
  ctx.save();
  ctx.scale(scale, scale);

  // Ion thruster glow
  const eng = ctx.createRadialGradient(-13, 0, 1, -15, 0, 11);
  eng.addColorStop(0, '#ffffff');
  eng.addColorStop(0.4, accent);
  eng.addColorStop(1, 'rgba(0,0,0,0)');
  ctx.fillStyle = eng;
  ctx.beginPath();
  ctx.arc(-14, 0, 10, 0, Math.PI * 2);
  ctx.fill();

  ctx.fillStyle = '#0b1220';
  ctx.strokeStyle = color;
  ctx.lineWidth = 2;

  if (cls === 'Corvette') {
    ctx.beginPath();
    ctx.moveTo(15, 0);
    ctx.lineTo(-10, -9);
    ctx.lineTo(-5, 0);
    ctx.lineTo(-10, 9);
    ctx.closePath();
    ctx.fill();
    ctx.stroke();
  } else if (cls === 'Cruiser') {
    ctx.beginPath();
    ctx.moveTo(17, 0);
    ctx.lineTo(6, -10);
    ctx.lineTo(-12, -10);
    ctx.lineTo(-15, -4);
    ctx.lineTo(-15, 4);
    ctx.lineTo(-12, 10);
    ctx.lineTo(6, 10);
    ctx.closePath();
    ctx.fill();
    ctx.stroke();
    ctx.fillStyle = accent;
    ctx.fillRect(-5, -3, 12, 6);
  } else if (cls === 'Artillery') {
    // Long railgun barrels
    ctx.beginPath();
    ctx.moveTo(20, -3);
    ctx.lineTo(-12, -5);
    ctx.lineTo(-12, 5);
    ctx.lineTo(20, 3);
    ctx.closePath();
    ctx.fill();
    ctx.stroke();
    ctx.strokeStyle = accent;
    ctx.beginPath();
    ctx.moveTo(2, 0);
    ctx.lineTo(20, 0);
    ctx.stroke();
  } else if (cls === 'Dreadnought') {
    // Massive flagship hull with twin wing pylons & glowing reactor core
    ctx.beginPath();
    ctx.moveTo(22, 0);
    ctx.lineTo(10, -13);
    ctx.lineTo(-14, -14);
    ctx.lineTo(-18, -5);
    ctx.lineTo(-14, 0);
    ctx.lineTo(-18, 5);
    ctx.lineTo(-14, 14);
    ctx.lineTo(10, 13);
    ctx.closePath();
    ctx.fill();
    ctx.stroke();
    ctx.fillStyle = '#facc15';
    ctx.beginPath();
    ctx.arc(2, 0, 4.5, 0, Math.PI * 2);
    ctx.fill();
  } else if (cls === 'GSV') {
    // Culture General Systems Vehicle: sleek luminous ovoid field-enclosure hull
    ctx.strokeStyle = 'rgba(56, 189, 248, 0.7)';
    ctx.lineWidth = 1.5;
    ctx.beginPath();
    ctx.ellipse(0, 0, 23, 14, 0, 0, Math.PI * 2);
    ctx.stroke();

    ctx.fillStyle = '#0f172a';
    ctx.strokeStyle = '#facc15';
    ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.ellipse(0, 0, 18, 9.5, 0, 0, Math.PI * 2);
    ctx.fill();
    ctx.stroke();

    ctx.fillStyle = '#38bdf8';
    ctx.beginPath();
    ctx.ellipse(2, 0, 9, 4, 0, 0, Math.PI * 2);
    ctx.fill();
  } else {
    // Carrier twin flight decks
    ctx.fillRect(-13, -11, 24, 7);
    ctx.strokeRect(-13, -11, 24, 7);
    ctx.fillRect(-13, 4, 24, 7);
    ctx.strokeRect(-13, 4, 24, 7);
    ctx.fillStyle = accent;
    ctx.fillRect(-6, -4, 12, 8);
  }
  ctx.restore();
}

function drawGroundUnitVector(
  ctx: CanvasRenderingContext2D,
  cls: UnitClass,
  color: string,
  accent: string,
) {
  ctx.save();
  ctx.fillStyle = '#0b1220';
  ctx.strokeStyle = color;
  ctx.lineWidth = 2;

  if (cls === 'Armor') {
    // Heavy Hover-Tank hull + turret
    ctx.beginPath();
    ctx.roundRect(-15, -10, 30, 20, 4);
    ctx.fill();
    ctx.stroke();
    ctx.fillStyle = accent;
    ctx.beginPath();
    ctx.arc(0, 0, 5.5, 0, Math.PI * 2);
    ctx.fill();
    ctx.strokeStyle = '#ffffff';
    ctx.lineWidth = 2.4;
    ctx.beginPath();
    ctx.moveTo(4, 0);
    ctx.lineTo(18, 0);
    ctx.stroke();
  } else if (cls === 'SiegeArtillery') {
    // Tracked siege platform + elevated mortar barrel
    ctx.fillRect(-14, -10, 24, 20);
    ctx.strokeRect(-14, -10, 24, 20);
    ctx.strokeStyle = accent;
    ctx.lineWidth = 3.5;
    ctx.beginPath();
    ctx.moveTo(-4, 0);
    ctx.lineTo(17, -11);
    ctx.stroke();
  } else if (cls === 'Specialist') {
    // Ascension Specialist diamond aura
    ctx.beginPath();
    ctx.moveTo(0, -14);
    ctx.lineTo(13, 0);
    ctx.lineTo(0, 14);
    ctx.lineTo(-13, 0);
    ctx.closePath();
    ctx.fill();
    ctx.stroke();
    ctx.fillStyle = '#c084fc';
    ctx.beginPath();
    ctx.arc(0, 0, 5, 0, Math.PI * 2);
    ctx.fill();
  } else {
    // Mechanized Infantry squad chevrons
    for (const [ox, oy] of [
      [-6, -6],
      [6, 0],
      [-6, 6],
    ]) {
      ctx.fillStyle = accent;
      ctx.beginPath();
      ctx.arc(ox, oy, 4.2, 0, Math.PI * 2);
      ctx.fill();
      ctx.stroke();
    }
  }
  ctx.restore();
}

export const TacticalView: React.FC<Props> = ({
  battle,
  playerEmpireId,
  preview,
  reachableTiles,
  onRequestReachable,
  onAction,
  onPreview,
  onAutoResolve,
}) => {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const [selectedUnitId, setSelectedUnitId] = useState<number | null>(null);
  const [mode, setMode] = useState<ActionMode>('Move');
  const [hoverPos, setHoverPos] = useState<Pos | null>(null);

  const selectedUnit: TacticalUnit | undefined = useMemo(
    () => battle.units.find((u) => u.id === selectedUnitId && u.hp > 0),
    [battle.units, selectedUnitId],
  );

  const playerTeam = battle.attacker_empire_id === playerEmpireId ? 'Attacker' : 'Defender';
  const isPlayerTurn = battle.active_team === playerTeam;
  const ascensionPower =
    playerTeam === 'Attacker' ? battle.attacker_ascension : battle.defender_ascension;
  const ascensionUsed =
    playerTeam === 'Attacker' ? battle.attacker_ascension_used : battle.defender_ascension_used;

  useEffect(() => {
    if (selectedUnitId !== null) {
      onRequestReachable(selectedUnitId);
    }
  }, [selectedUnitId, battle.turn, battle.active_team, battle.units]);

  const stateRef = useRef({
    battle,
    selectedUnitId,
    selectedUnit,
    mode,
    hoverPos,
    reachableTiles,
    playerTeam,
  });
  stateRef.current = {
    battle,
    selectedUnitId,
    selectedUnit,
    mode,
    hoverPos,
    reachableTiles,
    playerTeam,
  };

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    canvas.width = CANVAS_SIZE * dpr;
    canvas.height = CANVAS_SIZE * dpr;

    let rafId = 0;

    const render = (now: number) => {
      const t = now * 0.001;
      const {
        battle: b,
        selectedUnitId: selId,
        selectedUnit: selU,
        mode: curMode,
        hoverPos: hover,
        reachableTiles: reach,
      } = stateRef.current;

      ctx.save();
      ctx.scale(dpr, dpr);

      if (b.mode === 'Space') {
        renderOrbitalSpace(ctx, b, t, selId, selU, curMode, hover, reach);
      } else {
        renderPlanetaryGround(ctx, b, t, selId, selU, curMode, hover, reach);
      }

      ctx.restore();
      rafId = requestAnimationFrame(render);
    };

    rafId = requestAnimationFrame(render);
    return () => cancelAnimationFrame(rafId);
  }, []);

  const hitTest = (e: React.MouseEvent<HTMLCanvasElement>): Pos | null => {
    const canvas = canvasRef.current;
    if (!canvas) return null;
    const rect = canvas.getBoundingClientRect();
    const mx = ((e.clientX - rect.left) / rect.width) * CANVAS_SIZE;
    const my = ((e.clientY - rect.top) / rect.height) * CANVAS_SIZE;

    if (battle.mode === 'Space') {
      const numRings = battle.system_layout?.num_rings ?? battle.grid.length;
      let best: Pos | null = null;
      let bestDist = 34;
      for (let r = 0; r < numRings; r++) {
        for (let s = 0; s < 8; s++) {
          const p = orbitToScreen(s, r, numRings);
          const d = Math.hypot(p.x - mx, p.y - my);
          if (d < bestDist) {
            bestDist = d;
            best = { x: s, y: r };
          }
        }
      }
      return best;
    } else {
      const pad = 28;
      const cell = (CANVAS_SIZE - pad * 2) / 7;
      const gx = Math.floor((mx - pad) / cell);
      const gy = Math.floor((my - pad) / cell);
      if (gx >= 0 && gx < 7 && gy >= 0 && gy < 7) {
        return { x: gx, y: gy };
      }
      return null;
    }
  };

  const handleCanvasMove = (e: React.MouseEvent<HTMLCanvasElement>) => {
    const pos = hitTest(e);
    setHoverPos(pos);
    if (!pos || !isPlayerTurn) return;
    if (mode === 'OrbitalBombard') {
      onPreview({ OrbitalBombard: { target: pos } });
    } else if (selectedUnit && (mode === 'Attack' || mode === 'Signature')) {
      onPreview(
        mode === 'Signature'
          ? { Signature: { unit_id: selectedUnit.id, target: pos } }
          : { Attack: { unit_id: selectedUnit.id, target: pos } },
      );
    }
  };

  const handleCanvasClick = (e: React.MouseEvent<HTMLCanvasElement>) => {
    if (!isPlayerTurn) return;
    const pos = hitTest(e);
    if (!pos) return;

    if (mode === 'OrbitalBombard') {
      onAction({ OrbitalBombard: { target: pos } });
      setMode('Move');
      return;
    }

    const occupant = battle.units.find(
      (u) => u.hp > 0 && u.pos.x === pos.x && u.pos.y === pos.y,
    );

    if (occupant && occupant.team === playerTeam) {
      setSelectedUnitId(occupant.id);
      setMode(occupant.moved ? 'Signature' : 'Move');
      return;
    }

    if (!selectedUnit) return;

    if (mode === 'Move' && !selectedUnit.moved && !occupant) {
      onAction({ Move: { unit_id: selectedUnit.id, to: pos } });
      setMode('Signature');
    } else if (mode === 'Attack' && !selectedUnit.acted) {
      onAction({ Attack: { unit_id: selectedUnit.id, target: pos } });
    } else if (mode === 'Signature' && !selectedUnit.acted) {
      onAction({ Signature: { unit_id: selectedUnit.id, target: pos } });
    } else if (mode === 'Ascension' && !ascensionUsed) {
      onAction({ Ascension: { unit_id: selectedUnit.id, target: pos } });
    }
  };

  return (
    <div className="tactical-overlay">
      <div className="tactical-modal">
        <div className="tactical-header">
          <div style={{ display: 'flex', alignItems: 'center', gap: 12 }}>
            <img
              src="/portraits/high_admiral.jpg"
              alt="High Admiral"
              className="portrait-sm"
            />
            <div>
              <h2>
                {battle.mode === 'Space' ? '🪐 Orbital Engagement' : '🏔️ Planetary Invasion'} —{' '}
                {battle.system_name}
              </h2>
              <p className="sub">
                Turn {battle.turn} / {battle.max_turns} · Active: <strong>{battle.active_team}</strong>{' '}
                · Objectives: <span className="cyan">You {battle.attacker_vp} VP</span> —{' '}
                <span className="rose">Enemy {battle.defender_vp} VP</span>
                {battle.mode === 'Ground' && (
                  <>
                    {' '}
                    · <span className="rose">🔥 City Devastation: {Math.round(battle.planet_devastation)}%</span>
                  </>
                )}
              </p>
            </div>
          </div>
          <div className="tactical-header-actions">
            <button className="btn-secondary" onClick={onAutoResolve}>
              ⚡ Auto-Resolve
            </button>
            <button
              className="btn-primary"
              disabled={!isPlayerTurn}
              onClick={() => onAction('EndTurn')}
            >
              End Turn →
            </button>
          </div>
        </div>

        <div className="tactical-body">
          <div className="tactical-canvas-frame">
            <canvas
              ref={canvasRef}
              className="tactical-canvas"
              onMouseMove={handleCanvasMove}
              onMouseLeave={() => setHoverPos(null)}
              onClick={handleCanvasClick}
            />
          </div>

          <div className="tactical-sidebar">
            {battle.mode === 'Ground' && playerTeam === 'Attacker' && (
              <div className="card orbital-card">
                <div className="card-row">
                  <h4>☄️ Orbital Supremacy</h4>
                  <span className="status-pill">{battle.orbital_bombardments_left} Strikes</span>
                </div>
                <p className="muted small">
                  4 dmg + shatters Strongpoints. Blocked by active Planetary Shield Domes.
                </p>
                <button
                  className={mode === 'OrbitalBombard' ? 'btn-warn' : 'btn-primary'}
                  disabled={
                    !isPlayerTurn ||
                    battle.orbital_bombardments_left === 0 ||
                    battle.orbital_bombardment_used_this_turn
                  }
                  onClick={() =>
                    setMode(mode === 'OrbitalBombard' ? 'Move' : 'OrbitalBombard')
                  }
                >
                  {mode === 'OrbitalBombard'
                    ? '🎯 Select Bombardment Target...'
                    : '☄️ Call Orbital Bombardment'}
                </button>
              </div>
            )}

            <div className="card">
              <h3>Selected Unit</h3>
              {selectedUnit ? (
                <>
                  <p className="unit-statline">
                    <strong>{selectedUnit.class}</strong> · HP {selectedUnit.hp}/
                    {selectedUnit.max_hp}
                    {battle.mode === 'Space' && (
                      <span className="cyan">
                        {' '}
                        · Δv {selectedUnit.delta_v}/{selectedUnit.max_delta_v}
                      </span>
                    )}
                    {' '}· Atk {selectedUnit.attack} · Rng {selectedUnit.min_range}–
                    {selectedUnit.max_range}
                  </p>
                  <div className="action-buttons">
                    <button
                      className={mode === 'Move' ? 'btn-active' : 'btn-secondary'}
                      disabled={selectedUnit.moved}
                      onClick={() => setMode('Move')}
                    >
                      {battle.mode === 'Space'
                        ? `1. Burn Δv (${selectedUnit.moved ? 'Done' : `${selectedUnit.delta_v} Δv`})`
                        : `1. Advance (${selectedUnit.moved ? 'Done' : 'Ready'})`}
                    </button>
                    <button
                      className={mode === 'Attack' ? 'btn-active' : 'btn-secondary'}
                      disabled={selectedUnit.acted}
                      onClick={() => setMode('Attack')}
                    >
                      2. Standard Fire
                    </button>
                    <button
                      className={mode === 'Signature' ? 'btn-active' : 'btn-secondary'}
                      disabled={selectedUnit.acted}
                      onClick={() => {
                        if (selectedUnit.class === 'Cruiser' || selectedUnit.class === 'Infantry') {
                          onAction({
                            Signature: { unit_id: selectedUnit.id, target: selectedUnit.pos },
                          });
                        } else {
                          setMode('Signature');
                        }
                      }}
                    >
                      3. Signature Ability
                    </button>
                    <button
                      className="btn-secondary"
                      disabled={selectedUnit.acted}
                      onClick={() => onAction({ Brace: { unit_id: selectedUnit.id } })}
                    >
                      4. Brace (+2 Shield)
                    </button>
                    {ascensionPower !== 'None' && (
                      <button
                        className={mode === 'Ascension' ? 'btn-active' : 'btn-accent'}
                        disabled={ascensionUsed}
                        onClick={() => setMode('Ascension')}
                      >
                        ✦ {ascensionPower} {ascensionUsed ? '(Used)' : ''}
                      </button>
                    )}
                  </div>
                </>
              ) : (
                <p className="muted small">
                  Click one of your cyan units on the tactical map to command it.
                </p>
              )}
            </div>

            {preview && preview.valid && (
              <div className={`card preview-card ${preview.blocked_by_shield ? 'blocked' : ''}`}>
                <h4>Deterministic Preview</h4>
                <p className="preview-summary">{preview.summary}</p>
              </div>
            )}

            <div className="card legend-card">
              <h4>{battle.mode === 'Space' ? 'Orbital Mechanics' : 'Planetary Doctrine'}</h4>
              {battle.mode === 'Space' ? (
                <ul>
                  <li>
                    <strong>Free Orbital Drift</strong>: Low Orbit +2, Mid +1, High 0 CCW each round.
                  </li>
                  <li>
                    <strong>Delta-V Burns</strong>: 1 Δv prograde/retrograde, 2 Δv Hohmann ring change.
                  </li>
                  <li>
                    <strong>High Orbit Advantage</strong>: Firing inward down the gravity well deals +1 dmg.
                  </li>
                </ul>
              ) : (
                <ul>
                  <li>
                    <strong>Defense Favored</strong>: Cities/Bases (-2 dmg), Strongpoints (-3 dmg &amp; counter-fire), Uphill (-1 dmg).
                  </li>
                  <li>
                    <strong>Planetary Shields</strong>: Blue domes block Orbital Bombardment. Destroy the Shield Generator!
                  </li>
                </ul>
              )}
            </div>

            <div className="card log-card">
              <h4>Combat Feed</h4>
              <div className="log-scroll">
                {[...battle.log].reverse().map((line, i) => (
                  <div key={i} className="log-line">
                    {line}
                  </div>
                ))}
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
};

/* ---------------- ORBITAL SOLAR SYSTEM RENDERER ---------------- */
function renderOrbitalSpace(
  ctx: CanvasRenderingContext2D,
  battle: TacticalState,
  t: number,
  selId: number | null,
  selU: TacticalUnit | undefined,
  mode: ActionMode,
  hover: Pos | null,
  reachable: ReachableTile[],
) {
  const cx = CANVAS_SIZE / 2;
  const cy = CANVAS_SIZE / 2;
  const layout = battle.system_layout;
  const numRings = layout?.num_rings ?? battle.grid.length;
  const radii = orbitRadiiFor(numRings);
  const ringDrifts = layout?.ring_drifts ?? [2, 1, 0, 0];

  // Deep solar space backdrop
  const bg = ctx.createRadialGradient(cx, cy, 20, cx, cy, 320);
  bg.addColorStop(0, '#1e1b4b');
  bg.addColorStop(0.35, '#0b1124');
  bg.addColorStop(1, '#03060d');
  ctx.fillStyle = bg;
  ctx.fillRect(0, 0, CANVAS_SIZE, CANVAS_SIZE);

  // Subtle background stars
  ctx.fillStyle = 'rgba(255,255,255,0.28)';
  for (let i = 0; i < 65; i++) {
    const sx = (i * 197) % CANVAS_SIZE;
    const sy = (i * 331) % CANVAS_SIZE;
    ctx.fillRect(sx, sy, 1.3, 1.3);
  }

  // Concentric Orbital Rings (3 or 4 custom rings)
  for (let r = 0; r < numRings; r++) {
    const rad = radii[r];
    const drift = ringDrifts[r] ?? 0;
    ctx.strokeStyle =
      r === 0
        ? 'rgba(251, 146, 60, 0.38)'
        : r === numRings - 1
          ? 'rgba(148, 163, 184, 0.28)'
          : 'rgba(56, 189, 248, 0.32)';
    ctx.lineWidth = 1.6;
    ctx.beginPath();
    ctx.arc(cx, cy, rad, 0, Math.PI * 2);
    ctx.stroke();

    ctx.fillStyle = 'rgba(148, 163, 184, 0.7)';
    ctx.font = '600 9px ui-monospace, monospace';
    ctx.textAlign = 'center';
    ctx.fillText(`ORBIT ${r + 1} (+${drift} DRIFT)`, cx, cy - rad - 5);
  }

  // Radial sector lines
  ctx.strokeStyle = 'rgba(148, 163, 184, 0.1)';
  ctx.lineWidth = 1;
  for (let s = 0; s < 8; s++) {
    const a = -((s * Math.PI * 2) / 8) - Math.PI / 2;
    ctx.beginPath();
    ctx.moveTo(cx + Math.cos(a) * 58, cy + Math.sin(a) * 58);
    ctx.lineTo(cx + Math.cos(a) * 265, cy + Math.sin(a) * 265);
    ctx.stroke();
  }

  // Central Star colored by StarClass
  const sc = layout?.star_class ?? 'YellowMainSequence';
  const [cMid, cOuter, cCore] =
    sc === 'BlueGiant'
      ? ['#60a5fa', 'rgba(37, 99, 235, 0.45)', '#2563eb']
      : sc === 'RedDwarf'
        ? ['#fb7185', 'rgba(225, 29, 72, 0.45)', '#be123c']
        : sc === 'NeutronStar'
          ? ['#e9d5ff', 'rgba(168, 85, 247, 0.5)', '#9333ea']
          : ['#fbbf24', 'rgba(249, 115, 22, 0.45)', '#ea580c'];

  const starPulse = 36 + Math.sin(t * 2.5) * 3;
  const corona = ctx.createRadialGradient(cx, cy, 8, cx, cy, starPulse + 24);
  corona.addColorStop(0, '#ffffff');
  corona.addColorStop(0.35, cMid);
  corona.addColorStop(0.65, cOuter);
  corona.addColorStop(1, 'rgba(0,0,0,0)');
  ctx.fillStyle = corona;
  ctx.beginPath();
  ctx.arc(cx, cy, starPulse + 24, 0, Math.PI * 2);
  ctx.fill();

  const core = ctx.createRadialGradient(cx - 6, cy - 6, 4, cx, cy, 28);
  core.addColorStop(0, '#ffffff');
  core.addColorStop(0.6, cMid);
  core.addColorStop(1, cCore);
  ctx.fillStyle = core;
  ctx.beginPath();
  ctx.arc(cx, cy, 28, 0, Math.PI * 2);
  ctx.fill();

  const reachMap = new Map(reachable.map((r) => [`${r.pos.x},${r.pos.y}`, r.cost]));

  // Draw Orbital Nodes + Terrain
  for (let r = 0; r < numRings; r++) {
    for (let s = 0; s < 8; s++) {
      const { x, y } = orbitToScreen(s, r, numRings);
      const terrain: Terrain = battle.grid[r][s];
      const dvCost = reachMap.get(`${s},${r}`);
      const isHover = hover && hover.x === s && hover.y === r;

      // Node base
      ctx.beginPath();
      ctx.arc(x, y, 22, 0, Math.PI * 2);
      if (terrain === 'Nebula') {
        const ng = ctx.createRadialGradient(x, y, 2, x, y, 28);
        ng.addColorStop(0, 'rgba(192, 132, 252, 0.55)');
        ng.addColorStop(1, 'rgba(88, 28, 135, 0)');
        ctx.fillStyle = ng;
        ctx.fill();
      } else if (terrain === 'GravityWell') {
        ctx.fillStyle = 'rgba(37, 99, 235, 0.25)';
        ctx.fill();
        ctx.strokeStyle = '#60a5fa';
        ctx.lineWidth = 1.2;
        ctx.stroke();
      } else {
        ctx.fillStyle = 'rgba(15, 23, 42, 0.55)';
        ctx.fill();
        ctx.strokeStyle = 'rgba(148, 163, 184, 0.22)';
        ctx.lineWidth = 1;
        ctx.stroke();
      }

      if (terrain === 'Asteroid') {
        // Faceted rock cluster
        ctx.fillStyle = '#64748b';
        ctx.strokeStyle = '#cbd5e1';
        ctx.lineWidth = 1.2;
        for (const [ox, oy, sz] of [
          [-6, -4, 9],
          [7, 4, 8],
          [-2, 8, 6],
        ]) {
          ctx.beginPath();
          ctx.moveTo(x + ox - sz, y + oy);
          ctx.lineTo(x + ox - sz * 0.4, y + oy - sz * 0.8);
          ctx.lineTo(x + ox + sz * 0.7, y + oy - sz * 0.5);
          ctx.lineTo(x + ox + sz, y + oy + sz * 0.4);
          ctx.lineTo(x + ox, y + oy + sz * 0.8);
          ctx.closePath();
          ctx.fill();
          ctx.stroke();
        }
      } else if (terrain === 'Station') {
        // Rotating Orbital Station
        ctx.save();
        ctx.translate(x, y);
        ctx.rotate(t * 0.4);
        ctx.strokeStyle = '#f59e0b';
        ctx.fillStyle = 'rgba(245, 158, 11, 0.22)';
        ctx.lineWidth = 2;
        ctx.beginPath();
        for (let k = 0; k < 6; k++) {
          const ka = (k * Math.PI) / 3;
          const kx = Math.cos(ka) * 16;
          const ky = Math.sin(ka) * 16;
          if (k === 0) ctx.moveTo(kx, ky);
          else ctx.lineTo(kx, ky);
        }
        ctx.closePath();
        ctx.fill();
        ctx.stroke();
        ctx.restore();
      }

      // Highlight reachable orbital burn nodes with Δv cost badge
      if (mode === 'Move' && dvCost !== undefined) {
        ctx.strokeStyle = '#38bdf8';
        ctx.lineWidth = isHover ? 3 : 2;
        ctx.beginPath();
        ctx.arc(x, y, 24, 0, Math.PI * 2);
        ctx.stroke();

        ctx.fillStyle = '#0284c7';
        ctx.beginPath();
        ctx.roundRect(x - 14, y + 14, 28, 14, 4);
        ctx.fill();
        ctx.fillStyle = '#ffffff';
        ctx.font = 'bold 9px ui-monospace, monospace';
        ctx.textAlign = 'center';
        ctx.fillText(`${dvCost}Δv`, x, y + 24);
      } else if (isHover) {
        ctx.strokeStyle = '#facc15';
        ctx.lineWidth = 2;
        ctx.beginPath();
        ctx.arc(x, y, 24, 0, Math.PI * 2);
        ctx.stroke();
      }
    }
  }

  // Draw Procedurally Generated Planets & Orbiting Moons
  if (layout) {
    for (const body of layout.bodies) {
      const { x, y } = orbitToScreen(body.sector, body.ring, numRings);
      const radius = body.kind === 'GasGiant' ? 14 : 9.5;

      // Gravity Slingshot ring for Gas Giants or multi-moon worlds
      if (body.kind === 'GasGiant' || body.moons >= 2) {
        ctx.save();
        ctx.strokeStyle = 'rgba(250, 204, 21, 0.35)';
        ctx.setLineDash([3, 3]);
        ctx.lineWidth = 1.2;
        ctx.beginPath();
        ctx.arc(x, y, 25, 0, Math.PI * 2);
        ctx.stroke();
        ctx.restore();
      }

      // Planet sphere
      const pg = ctx.createRadialGradient(x - 3, y - 3, 2, x, y, radius);
      pg.addColorStop(0, '#ffffff');
      pg.addColorStop(0.35, body.color);
      pg.addColorStop(1, '#0f172a');
      ctx.fillStyle = pg;
      ctx.beginPath();
      ctx.arc(x, y, radius, 0, Math.PI * 2);
      ctx.fill();

      // Gas Giant planetary rings
      if (body.kind === 'GasGiant') {
        ctx.save();
        ctx.translate(x, y);
        ctx.rotate(-0.35);
        ctx.strokeStyle = 'rgba(253, 224, 71, 0.65)';
        ctx.lineWidth = 2;
        ctx.beginPath();
        ctx.ellipse(0, 0, 21, 6, 0, 0, Math.PI * 2);
        ctx.stroke();
        ctx.restore();
      }

      // Orbiting Moons
      for (let m = 0; m < body.moons; m++) {
        const ma = t * (1.2 + m * 0.4) + m * 2.2;
        const mr = radius + 7 + m * 3.5;
        const mx = x + Math.cos(ma) * mr;
        const my = y + Math.sin(ma) * mr;
        ctx.fillStyle = '#e2e8f0';
        ctx.beginPath();
        ctx.arc(mx, my, 2.5, 0, Math.PI * 2);
        ctx.fill();
      }
    }
  }

  // Projected free orbital drift arc for selected ship
  if (selU) {
    const drift = ringDrifts[selU.pos.y] ?? 0;
    if (drift > 0) {
      const fromA = -((selU.pos.x * Math.PI * 2) / 8) - Math.PI / 2;
      const toA = -(((selU.pos.x + drift) * Math.PI * 2) / 8) - Math.PI / 2;
      ctx.save();
      ctx.strokeStyle = 'rgba(250, 204, 21, 0.75)';
      ctx.lineWidth = 2.5;
      ctx.setLineDash([5, 4]);
      ctx.beginPath();
      ctx.arc(cx, cy, radii[selU.pos.y], fromA, toA, true);
      ctx.stroke();
      ctx.restore();
    }
  }

  // Draw Telegraphed Strikes (Into the Breach-style Solar Flares / Gridfire danger zones!)
  for (const st of battle.telegraphed_strikes ?? []) {
    const { x, y } = orbitToScreen(st.target.x, st.target.y, numRings);
    const pulse = 22 + Math.sin(t * 9) * 3;
    ctx.save();
    ctx.fillStyle = 'rgba(239, 68, 68, 0.25)';
    ctx.strokeStyle = '#f97316';
    ctx.lineWidth = 2.4;
    ctx.beginPath();
    ctx.arc(x, y, pulse, 0, Math.PI * 2);
    ctx.fill();
    ctx.stroke();
    ctx.fillStyle = '#fde047';
    ctx.font = 'bold 8.5px ui-monospace, monospace';
    ctx.textAlign = 'center';
    ctx.fillText(`⚠ FLARE ${st.damage}D`, x, y - 26);
    ctx.restore();
  }

  // Draw Ships
  for (const u of battle.units) {
    if (u.hp <= 0) continue;
    const { x, y, angle } = orbitToScreen(u.pos.x, u.pos.y, numRings);
    const isAtk = u.team === 'Attacker';
    const color = isAtk ? '#38bdf8' : '#f43f5e';
    const accent = isAtk ? '#bae6fd' : '#fda4af';

    if (u.id === selId) {
      ctx.strokeStyle = '#facc15';
      ctx.lineWidth = 2.4;
      ctx.beginPath();
      ctx.arc(x, y, 25, 0, Math.PI * 2);
      ctx.stroke();
    }

    if (u.shield > 0) {
      ctx.strokeStyle = 'rgba(56, 189, 248, 0.8)';
      ctx.lineWidth = 2;
      ctx.beginPath();
      ctx.arc(x, y, 20, 0, Math.PI * 2);
      ctx.stroke();
    }

    ctx.save();
    ctx.translate(x, y);
    ctx.rotate(angle - Math.PI / 2); // Align tangentially along CCW orbit
    drawShipVector(ctx, u.class, color, accent, 1.0);
    ctx.restore();

    // HP bar + Δv bar below ship
    ctx.fillStyle = 'rgba(2,6,23,0.85)';
    ctx.fillRect(x - 16, y - 26, 32, 8);
    ctx.fillStyle = '#4ade80';
    ctx.fillRect(x - 15, y - 25, 30 * (u.hp / u.max_hp), 3);
    ctx.fillStyle = '#38bdf8';
    ctx.fillRect(x - 15, y - 21, 30 * (u.delta_v / Math.max(1, u.max_delta_v)), 2);
  }
}

/* ---------------- PLANETARY TOPOGRAPHIC GROUND RENDERER ---------------- */
function renderPlanetaryGround(
  ctx: CanvasRenderingContext2D,
  battle: TacticalState,
  t: number,
  selId: number | null,
  _selU: TacticalUnit | undefined,
  mode: ActionMode,
  hover: Pos | null,
  reachable: ReachableTile[],
) {
  const pad = 28;
  const cell = (CANVAS_SIZE - pad * 2) / 7;

  // Planetary atmosphere border
  const bg = ctx.createLinearGradient(0, 0, CANVAS_SIZE, CANVAS_SIZE);
  bg.addColorStop(0, '#0c1824');
  bg.addColorStop(1, '#1a1625');
  ctx.fillStyle = bg;
  ctx.fillRect(0, 0, CANVAS_SIZE, CANVAS_SIZE);

  const reachMap = new Map(reachable.map((r) => [`${r.pos.x},${r.pos.y}`, r.cost]));

  // 1. Topographic elevation tiles + contour rings
  for (let y = 0; y < 7; y++) {
    for (let x = 0; x < 7; x++) {
      const px = pad + x * cell;
      const py = pad + y * cell;
      const terrain: Terrain = battle.grid[y][x];
      const elev = battle.elevation[y]?.[x] ?? 0;

      // Elevation-shaded base terrain
      let baseCol = '#1e2f2b'; // Lowland plains
      if (elev === 1) baseCol = '#3b372c'; // Elevated ridge plateau
      if (elev >= 2) baseCol = '#475569'; // Mountain peak

      ctx.fillStyle = baseCol;
      ctx.fillRect(px + 1, py + 1, cell - 2, cell - 2);

      // Topographic contour lines for elevation > 0
      if (elev >= 1) {
        ctx.strokeStyle = 'rgba(253, 224, 71, 0.22)';
        ctx.lineWidth = 1;
        ctx.strokeRect(px + 5, py + 5, cell - 10, cell - 10);
      }

      // Draw specific planetary features
      const cx = px + cell / 2;
      const cy = py + cell / 2;

      if (terrain === 'Mountain') {
        // Shaded jagged mountain peak with snow cap
        ctx.fillStyle = '#64748b';
        ctx.beginPath();
        ctx.moveTo(cx, py + 10);
        ctx.lineTo(px + cell - 10, py + cell - 10);
        ctx.lineTo(px + 10, py + cell - 10);
        ctx.closePath();
        ctx.fill();
        ctx.fillStyle = '#e2e8f0';
        ctx.beginPath();
        ctx.moveTo(cx, py + 10);
        ctx.lineTo(cx + 9, py + 24);
        ctx.lineTo(cx - 9, py + 24);
        ctx.closePath();
        ctx.fill();
      } else if (terrain === 'City') {
        // Illuminated metropolitan towers
        ctx.fillStyle = '#1e293b';
        ctx.strokeStyle = '#fbbf24';
        ctx.lineWidth = 1.2;
        for (const [bx, by, bw, bh] of [
          [-18, -6, 10, 22],
          [-6, -16, 12, 32],
          [8, -10, 11, 26],
        ]) {
          ctx.fillRect(cx + bx, cy + by, bw, bh);
          ctx.strokeRect(cx + bx, cy + by, bw, bh);
        }
        ctx.fillStyle = '#fde047';
        ctx.font = 'bold 8px ui-monospace, monospace';
        ctx.textAlign = 'center';
        ctx.fillText('CITY +2D', cx, py + cell - 5);
      } else if (terrain === 'MilitaryBase') {
        // Starport / Command Base pad
        ctx.strokeStyle = '#38bdf8';
        ctx.fillStyle = 'rgba(14, 165, 233, 0.18)';
        ctx.lineWidth = 1.6;
        ctx.beginPath();
        ctx.arc(cx, cy, 18, 0, Math.PI * 2);
        ctx.fill();
        ctx.stroke();
        ctx.fillStyle = '#bae6fd';
        ctx.font = 'bold 8px ui-monospace, monospace';
        ctx.textAlign = 'center';
        ctx.fillText('BASE +2D', cx, py + cell - 5);
      } else if (terrain === 'Strongpoint') {
        // Heavily fortified hexagonal bunker bastion
        ctx.fillStyle = '#334155';
        ctx.strokeStyle = '#f97316';
        ctx.lineWidth = 2;
        ctx.beginPath();
        for (let k = 0; k < 6; k++) {
          const ka = (k * Math.PI) / 3;
          const kx = cx + Math.cos(ka) * 19;
          const ky = cy + Math.sin(ka) * 19;
          if (k === 0) ctx.moveTo(kx, ky);
          else ctx.lineTo(kx, ky);
        }
        ctx.closePath();
        ctx.fill();
        ctx.stroke();
        ctx.fillStyle = '#fdba74';
        ctx.font = 'bold 8px ui-monospace, monospace';
        ctx.textAlign = 'center';
        ctx.fillText('FORT +3D', cx, py + cell - 5);
      } else if (terrain === 'ShieldGenerator') {
        // Glowing Shield Emitter pylon
        ctx.fillStyle = '#0ea5e9';
        ctx.beginPath();
        ctx.arc(cx, cy, 11, 0, Math.PI * 2);
        ctx.fill();
        ctx.strokeStyle = '#e0f2fe';
        ctx.lineWidth = 2;
        ctx.stroke();
        ctx.fillStyle = '#7dd3fc';
        ctx.font = 'bold 8px ui-monospace, monospace';
        ctx.textAlign = 'center';
        ctx.fillText('SHIELD GEN', cx, py + cell - 5);
      }

      // Elevation badge in top-left corner
      if (elev === 1) {
        ctx.fillStyle = 'rgba(253, 224, 71, 0.7)';
        ctx.font = 'bold 8px ui-monospace, monospace';
        ctx.textAlign = 'left';
        ctx.fillText('▲H1', px + 4, py + 11);
      }

      // Reachable highlight
      if (mode === 'Move' && reachMap.has(`${x},${y}`)) {
        ctx.strokeStyle = '#38bdf8';
        ctx.lineWidth = 2;
        ctx.strokeRect(px + 2, py + 2, cell - 4, cell - 4);
      }
    }
  }

  // 2. Pulsing Planetary Shield Domes (covering radius-2 zones)
  for (const dome of battle.shield_domes) {
    if (dome.hp <= 0) continue;
    const dcx = pad + (dome.pos.x + 0.5) * cell;
    const dcy = pad + (dome.pos.y + 0.5) * cell;
    const rad = (dome.radius + 0.5) * cell;
    const pulse = 0.22 + 0.08 * Math.sin(t * 3);

    const sg = ctx.createRadialGradient(dcx, dcy, rad * 0.2, dcx, dcy, rad);
    sg.addColorStop(0, 'rgba(56, 189, 248, 0.04)');
    sg.addColorStop(0.85, `rgba(56, 189, 248, ${pulse})`);
    sg.addColorStop(1, 'rgba(125, 211, 252, 0.65)');
    ctx.fillStyle = sg;
    ctx.beginPath();
    ctx.arc(dcx, dcy, rad, 0, Math.PI * 2);
    ctx.fill();

    ctx.save();
    ctx.strokeStyle = 'rgba(125, 211, 252, 0.8)';
    ctx.lineWidth = 2;
    ctx.setLineDash([8, 5]);
    ctx.lineDashOffset = -t * 16;
    ctx.beginPath();
    ctx.arc(dcx, dcy, rad, 0, Math.PI * 2);
    ctx.stroke();
    ctx.restore();

    // Shield HP label
    ctx.fillStyle = '#e0f2fe';
    ctx.font = 'bold 9px ui-monospace, monospace';
    ctx.textAlign = 'center';
    ctx.fillText(`SHIELD ${dome.hp}/${dome.max_hp}`, dcx, dcy - 16);
  }

  // 3. Ground Units
  for (const u of battle.units) {
    if (u.hp <= 0) continue;
    const ux = pad + (u.pos.x + 0.5) * cell;
    const uy = pad + (u.pos.y + 0.5) * cell;
    const isAtk = u.team === 'Attacker';
    const color = isAtk ? '#38bdf8' : '#f43f5e';
    const accent = isAtk ? '#bae6fd' : '#fda4af';

    if (u.id === selId) {
      ctx.strokeStyle = '#facc15';
      ctx.lineWidth = 2.4;
      ctx.strokeRect(
        pad + u.pos.x * cell + 2,
        pad + u.pos.y * cell + 2,
        cell - 4,
        cell - 4,
      );
    }

    ctx.save();
    ctx.translate(ux, uy);
    if (!isAtk) ctx.scale(-1, 1);
    drawGroundUnitVector(ctx, u.class, color, accent);
    ctx.restore();

    // HP bar
    ctx.fillStyle = 'rgba(2,6,23,0.85)';
    ctx.fillRect(ux - 18, uy - 24, 36, 6);
    ctx.fillStyle = '#4ade80';
    ctx.fillRect(ux - 17, uy - 23, 34 * (u.hp / u.max_hp), 4);
  }

  // 4. Orbital Bombardment Reticle on Hover
  if (hover) {
    const hx = pad + (hover.x + 0.5) * cell;
    const hy = pad + (hover.y + 0.5) * cell;
    if (mode === 'OrbitalBombard') {
      const shielded = battle.shield_domes.some(
        (d) =>
          d.hp > 0 &&
          Math.abs(d.pos.x - hover.x) + Math.abs(d.pos.y - hover.y) <= d.radius,
      );
      ctx.save();
      ctx.strokeStyle = shielded ? '#38bdf8' : '#ef4444';
      ctx.lineWidth = 2.5;
      ctx.beginPath();
      ctx.arc(hx, hy, 22 + Math.sin(t * 8) * 3, 0, Math.PI * 2);
      ctx.stroke();
      ctx.fillStyle = shielded ? '#7dd3fc' : '#fca5a5';
      ctx.font = 'bold 9px ui-monospace, monospace';
      ctx.textAlign = 'center';
      ctx.fillText(shielded ? 'SHIELD BLOCKED' : 'ORBITAL STRIKE', hx, hy - 28);
      ctx.restore();
    } else {
      ctx.strokeStyle = '#facc15';
      ctx.lineWidth = 1.8;
      ctx.strokeRect(pad + hover.x * cell + 2, pad + hover.y * cell + 2, cell - 4, cell - 4);
    }
  }
}
