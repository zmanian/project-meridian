import React, { useEffect, useRef } from 'react';
import { GalaxyState, StarSystem } from '../types';

interface Props {
  galaxy: GalaxyState;
  selectedSystemId: number | null;
  selectedFleetId: number | null;
  onSelectSystem: (system: StarSystem) => void;
  onEnterSystem?: (system: StarSystem) => void;
}

const LOGICAL_W = 960;
const LOGICAL_H = 580;

// Deterministic starfield for crisp animated twinkling
const STARS = Array.from({ length: 220 }, (_, i) => {
  const s1 = Math.sin(i * 12.9898) * 43758.5453;
  const s2 = Math.sin(i * 78.233) * 43758.5453;
  const x = (s1 - Math.floor(s1)) * LOGICAL_W;
  const y = (s2 - Math.floor(s2)) * LOGICAL_H;
  const r = i % 11 === 0 ? 1.8 : i % 3 === 0 ? 1.1 : 0.65;
  const colors = ['#e2e8f0', '#bae6fd', '#fde68a', '#f5d0fe', '#ffffff'];
  return { x, y, r, color: colors[i % colors.length], phase: i * 0.7 };
});

export const GalaxyMap: React.FC<Props> = ({
  galaxy,
  selectedSystemId,
  selectedFleetId,
  onSelectSystem,
  onEnterSystem,
}) => {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const stateRef = useRef({ galaxy, selectedSystemId, selectedFleetId });
  stateRef.current = { galaxy, selectedSystemId, selectedFleetId };

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    canvas.width = LOGICAL_W * dpr;
    canvas.height = LOGICAL_H * dpr;

    let rafId = 0;

    const render = (now: number) => {
      const t = now * 0.001;
      const { galaxy: g, selectedSystemId: selSys, selectedFleetId: selFleet } = stateRef.current;

      ctx.save();
      ctx.scale(dpr, dpr);

      // 1. Deep impasto obsidian-indigo void + multi-layered painterly nebula washes
      const bg = ctx.createRadialGradient(460, 290, 40, 480, 290, 620);
      bg.addColorStop(0, '#11182c');
      bg.addColorStop(0.55, '#090d1a');
      bg.addColorStop(1, '#04060d');
      ctx.fillStyle = bg;
      ctx.fillRect(0, 0, LOGICAL_W, LOGICAL_H);

      const drawNebula = (x: number, y: number, rx: number, color: string) => {
        const ng = ctx.createRadialGradient(x, y, 10, x, y, rx);
        ng.addColorStop(0, color);
        ng.addColorStop(1, 'rgba(0,0,0,0)');
        ctx.fillStyle = ng;
        ctx.beginPath();
        ctx.arc(x, y, rx, 0, Math.PI * 2);
        ctx.fill();
      };
      // Slow Core ochre warmth → Middle Beyond cerulean → Outer Beyond bruised violet & gold
      drawNebula(155, 295, 250, 'rgba(217, 138, 56, 0.13)');
      drawNebula(240, 180, 210, 'rgba(103, 198, 227, 0.10)');
      drawNebula(480, 310, 240, 'rgba(56, 130, 178, 0.11)');
      drawNebula(740, 390, 270, 'rgba(180, 64, 96, 0.11)');
      drawNebula(765, 165, 250, 'rgba(155, 96, 214, 0.14)');
      drawNebula(520, 140, 190, 'rgba(212, 180, 131, 0.08)');

      // Gilded Zones of Thought astrolabe dividers (Vernor Vinge)
      ctx.save();
      ctx.strokeStyle = 'rgba(212, 180, 131, 0.18)';
      ctx.setLineDash([3, 7]);
      ctx.beginPath();
      ctx.moveTo(310, 20);
      ctx.lineTo(310, LOGICAL_H - 20);
      ctx.moveTo(630, 20);
      ctx.lineTo(630, LOGICAL_H - 20);
      ctx.stroke();
      ctx.setLineDash([]);
      ctx.fillStyle = 'rgba(212, 180, 131, 0.62)';
      ctx.font = '600 10px Cinzel, Georgia, serif';
      ctx.textAlign = 'center';
      ctx.fillText('SLOW CORE · +15% MINERALS', 160, 24);
      ctx.fillText('MIDDLE BEYOND', 470, 24);
      ctx.fillText('OUTER BEYOND · +20% RESEARCH', 795, 24);
      ctx.restore();

      // Delicate gilded astrolabe coordinate rings
      ctx.strokeStyle = 'rgba(212, 180, 131, 0.08)';
      ctx.lineWidth = 1;
      for (const r of [140, 270, 400]) {
        ctx.beginPath();
        ctx.arc(LOGICAL_W / 2, LOGICAL_H / 2, r, 0, Math.PI * 2);
        ctx.stroke();
      }

      // 2. Twinkling spectral starfield
      for (const s of STARS) {
        const alpha = 0.35 + 0.55 * Math.abs(Math.sin(t * 0.9 + s.phase));
        ctx.globalAlpha = alpha;
        ctx.fillStyle = s.color;
        ctx.beginPath();
        ctx.arc(s.x, s.y, s.r, 0, Math.PI * 2);
        ctx.fill();
      }
      ctx.globalAlpha = 1;

      const empireColor = (id: number | null) => {
        if (id === null) return '#64748b';
        return g.empires.find((e) => e.id === id)?.color ?? '#94a3b8';
      };

      const sysById = new Map(g.systems.map((s) => [s.id, s]));
      const playerEmp = g.empires.find((e) => !e.is_ai);
      const exploredSet = new Set(playerEmp?.explored_systems ?? []);

      // 3. Soft Empire Territory Fields (only in explored systems)
      for (const sys of g.systems) {
        if (sys.owner_id === null || !exploredSet.has(sys.id)) continue;
        const c = empireColor(sys.owner_id);
        const halo = ctx.createRadialGradient(sys.x, sys.y, 12, sys.x, sys.y, 82);
        halo.addColorStop(0, `${c}28`);
        halo.addColorStop(0.6, `${c}10`);
        halo.addColorStop(1, 'rgba(0,0,0,0)');
        ctx.fillStyle = halo;
        ctx.beginPath();
        ctx.arc(sys.x, sys.y, 82, 0, Math.PI * 2);
        ctx.fill();

        ctx.save();
        ctx.strokeStyle = `${c}44`;
        ctx.setLineDash([4, 6]);
        ctx.lineWidth = 1;
        ctx.beginPath();
        ctx.arc(sys.x, sys.y, 58, 0, Math.PI * 2);
        ctx.stroke();
        ctx.restore();
      }

      // 4. Luminous Hyperlanes (hide lanes to sealed Precursor Vault)
      for (const sys of g.systems) {
        if (sys.hidden_until_precursor) continue;
        for (const targetId of sys.hyperlanes) {
          if (targetId < sys.id) continue;
          const other = sysById.get(targetId);
          if (!other || other.hidden_until_precursor) continue;
          const sameOwner = sys.owner_id !== null && sys.owner_id === other.owner_id;
          const laneGrad = ctx.createLinearGradient(sys.x, sys.y, other.x, other.y);
          const colA = sameOwner ? `${empireColor(sys.owner_id)}88` : 'rgba(148, 163, 184, 0.25)';
          const colB = sameOwner ? `${empireColor(other.owner_id)}88` : 'rgba(148, 163, 184, 0.25)';
          laneGrad.addColorStop(0, colA);
          laneGrad.addColorStop(0.5, sameOwner ? `${empireColor(sys.owner_id)}44` : 'rgba(100, 116, 139, 0.14)');
          laneGrad.addColorStop(1, colB);
          ctx.strokeStyle = laneGrad;
          ctx.lineWidth = sameOwner ? 2.2 : 1.3;
          ctx.beginPath();
          ctx.moveTo(sys.x, sys.y);
          ctx.lineTo(other.x, other.y);
          ctx.stroke();
        }
      }

      // 5. Active Fleet Transit Paths with animated pulse
      for (const fleet of g.fleets) {
        if (fleet.path.length === 0) continue;
        const cur = sysById.get(fleet.system_id);
        if (!cur) continue;
        const color = empireColor(fleet.owner_id);
        ctx.save();
        ctx.strokeStyle = color;
        ctx.shadowColor = color;
        ctx.shadowBlur = 8;
        ctx.setLineDash([8, 6]);
        ctx.lineDashOffset = -t * 28;
        ctx.lineWidth = fleet.id === selFleet ? 3 : 2;
        ctx.beginPath();
        ctx.moveTo(cur.x, cur.y);
        for (const sid of fleet.path) {
          const next = sysById.get(sid);
          if (next) ctx.lineTo(next.x, next.y);
        }
        ctx.stroke();
        ctx.restore();
      }

      // 6. Volumetric Star Systems + Orbiting Planets (with Fog of War for Uncharted Systems)
      for (const sys of g.systems) {
        if (sys.hidden_until_precursor) continue;
        const isExplored = exploredSet.has(sys.id);
        const color = isExplored ? empireColor(sys.owner_id) : '#475569';
        const isSelected = sys.id === selSys;
        const hasBattle = g.active_battles.some((b) => b.system_id === sys.id);

        if (!isExplored) {
          // Uncharted fog-of-war star
          ctx.fillStyle = 'rgba(148, 163, 184, 0.35)';
          ctx.beginPath();
          ctx.arc(sys.x, sys.y, 7, 0, Math.PI * 2);
          ctx.fill();
          ctx.strokeStyle = isSelected ? '#facc15' : 'rgba(148, 163, 184, 0.45)';
          ctx.lineWidth = isSelected ? 2 : 1.2;
          ctx.setLineDash([3, 3]);
          ctx.beginPath();
          ctx.arc(sys.x, sys.y, 14, 0, Math.PI * 2);
          ctx.stroke();
          ctx.setLineDash([]);

          ctx.fillStyle = '#64748b';
          ctx.font = '600 10.5px ui-monospace, monospace';
          ctx.textAlign = 'center';
          ctx.fillText('? Uncharted', sys.x, sys.y + 27);
          continue;
        }

        // Star outer corona colored by procedural StarClass
        const starCoreColor =
          sys.layout.star_class === 'BlueGiant'
            ? '#60a5fa'
            : sys.layout.star_class === 'RedDwarf'
              ? '#fb7185'
              : sys.layout.star_class === 'NeutronStar'
                ? '#e9d5ff'
                : '#fbbf24';
        const corona = ctx.createRadialGradient(sys.x, sys.y, 2, sys.x, sys.y, 26);
        corona.addColorStop(0, '#ffffff');
        corona.addColorStop(0.28, starCoreColor);
        corona.addColorStop(0.6, `${color}44`);
        corona.addColorStop(1, 'rgba(0,0,0,0)');
        ctx.fillStyle = corona;
        ctx.beginPath();
        ctx.arc(sys.x, sys.y, 26, 0, Math.PI * 2);
        ctx.fill();

        // Cross lens-flare
        ctx.strokeStyle = 'rgba(255,255,255,0.45)';
        ctx.lineWidth = 1;
        ctx.beginPath();
        ctx.moveTo(sys.x - 14, sys.y);
        ctx.lineTo(sys.x + 14, sys.y);
        ctx.moveTo(sys.x, sys.y - 14);
        ctx.lineTo(sys.x, sys.y + 14);
        ctx.stroke();

        // Render procedurally generated orbiting planets & moons
        if (sys.layout.bodies.length > 0) {
          sys.layout.bodies.forEach((body, idx) => {
            const orbitR = 13 + idx * 5.5;
            ctx.strokeStyle = 'rgba(226, 232, 240, 0.14)';
            ctx.lineWidth = 0.8;
            ctx.beginPath();
            ctx.arc(sys.x, sys.y, orbitR, 0, Math.PI * 2);
            ctx.stroke();

            const speed = 0.7 - idx * 0.12;
            const angle = t * speed + sys.id * 1.3 + idx * 2.1;
            const px = sys.x + Math.cos(angle) * orbitR;
            const py = sys.y + Math.sin(angle) * orbitR;
            ctx.fillStyle = body.color;
            ctx.beginPath();
            ctx.arc(px, py, body.kind === 'GasGiant' ? 3.4 : 2.3, 0, Math.PI * 2);
            ctx.fill();
          });
        }

        // Selection rotating reticle
        if (isSelected) {
          ctx.save();
          ctx.translate(sys.x, sys.y);
          ctx.rotate(t * 0.6);
          ctx.strokeStyle = '#facc15';
          ctx.lineWidth = 2;
          ctx.setLineDash([7, 5]);
          ctx.beginPath();
          ctx.arc(0, 0, 24, 0, Math.PI * 2);
          ctx.stroke();
          ctx.restore();
        }

        // Active battle pulsing ring
        if (hasBattle) {
          const pulse = 24 + Math.sin(t * 6) * 4;
          ctx.save();
          ctx.strokeStyle = '#ef4444';
          ctx.shadowColor = '#ef4444';
          ctx.shadowBlur = 12;
          ctx.lineWidth = 2.5;
          ctx.beginPath();
          ctx.arc(sys.x, sys.y, pulse, 0, Math.PI * 2);
          ctx.stroke();
          ctx.restore();
        }

        // Exotic deposit diamond
        if (sys.has_exotics) {
          ctx.fillStyle = '#d8b4fe';
          ctx.font = 'bold 11px ui-monospace, monospace';
          ctx.textAlign = 'left';
          ctx.fillText('◆', sys.x + 15, sys.y - 10);
        }

        // Starbase Citadel Bastion hexagon around fortified chokepoints
        if (sys.starbase === 'CitadelBastion' || sys.starbase === 'Starport') {
          ctx.save();
          ctx.strokeStyle = sys.starbase === 'CitadelBastion' ? '#facc15' : 'rgba(226,232,240,0.45)';
          ctx.lineWidth = sys.starbase === 'CitadelBastion' ? 1.8 : 1;
          ctx.beginPath();
          const sr = sys.starbase === 'CitadelBastion' ? 16 : 13;
          for (let k = 0; k < 6; k++) {
            const a = (k * Math.PI) / 3;
            const sx = sys.x + Math.cos(a) * sr;
            const sy = sys.y + Math.sin(a) * sr;
            if (k === 0) ctx.moveTo(sx, sy);
            else ctx.lineTo(sx, sy);
          }
          ctx.closePath();
          ctx.stroke();
          ctx.restore();
        }

        // Crisp system name plate
        ctx.fillStyle = '#f1f5f9';
        ctx.font = '600 10px Inter, system-ui, sans-serif';
        ctx.textAlign = 'center';
        ctx.fillText(sys.name, sys.x, sys.y + 27);
      }

      // 7. Sleek Vector Fleet Icons (hide alien fleets inside uncharted fog-of-war)
      const fleetsBySys = new Map<number, typeof g.fleets>();
      for (const f of g.fleets) {
        if (f.owner_id !== 1 && !exploredSet.has(f.system_id)) continue;
        const arr = fleetsBySys.get(f.system_id) ?? [];
        arr.push(f);
        fleetsBySys.set(f.system_id, arr);
      }

      for (const [sid, list] of fleetsBySys.entries()) {
        const sys = sysById.get(sid);
        if (!sys) continue;
        list.forEach((fleet, idx) => {
          // Interpolate slightly along path if in transit
          let fx = sys.x + 24 + idx * 28;
          let fy = sys.y - 22;
          let heading = -Math.PI / 4;
          if (fleet.path.length > 0) {
            const nextSys = sysById.get(fleet.path[0]);
            if (nextSys) {
              const p = Math.min(0.85, fleet.travel_progress);
              fx = sys.x + (nextSys.x - sys.x) * p;
              fy = sys.y + (nextSys.y - sys.y) * p;
              heading = Math.atan2(nextSys.y - sys.y, nextSys.x - sys.x);
            }
          }

          const color = empireColor(fleet.owner_id);
          const isSel = fleet.id === selFleet;

          ctx.save();
          ctx.translate(fx, fy);

          // Ship silhouette rotated toward heading
          ctx.save();
          ctx.rotate(heading);
          // Ion engine glow
          const eng = ctx.createRadialGradient(-9, 0, 1, -11, 0, 9);
          eng.addColorStop(0, '#ffffff');
          eng.addColorStop(0.4, color);
          eng.addColorStop(1, 'rgba(0,0,0,0)');
          ctx.fillStyle = eng;
          ctx.beginPath();
          ctx.arc(-10, 0, 8, 0, Math.PI * 2);
          ctx.fill();

          // Delta hull
          ctx.fillStyle = '#0f172a';
          ctx.strokeStyle = isSel ? '#facc15' : color;
          ctx.lineWidth = isSel ? 2.4 : 1.8;
          ctx.beginPath();
          ctx.moveTo(11, 0);
          ctx.lineTo(-7, -7);
          ctx.lineTo(-4, 0);
          ctx.lineTo(-7, 7);
          ctx.closePath();
          ctx.fill();
          ctx.stroke();
          ctx.restore();

          // Ship count badge
          ctx.fillStyle = '#f8fafc';
          ctx.font = 'bold 10px ui-monospace, monospace';
          ctx.textAlign = 'center';
          ctx.fillText(`${fleet.units.length}`, 0, -11);
          ctx.restore();
        });
      }

      ctx.restore();
      rafId = requestAnimationFrame(render);
    };

    rafId = requestAnimationFrame(render);
    return () => cancelAnimationFrame(rafId);
  }, []);

  const findClosest = (e: React.MouseEvent<HTMLCanvasElement>): StarSystem | null => {
    const canvas = canvasRef.current;
    if (!canvas) return null;
    const rect = canvas.getBoundingClientRect();
    const x = ((e.clientX - rect.left) / rect.width) * LOGICAL_W;
    const y = ((e.clientY - rect.top) / rect.height) * LOGICAL_H;

    let closest: StarSystem | null = null;
    let bestDist = 42;
    for (const sys of galaxy.systems) {
      if (sys.hidden_until_precursor) continue;
      const d = Math.hypot(sys.x - x, sys.y - y);
      if (d < bestDist) {
        bestDist = d;
        closest = sys;
      }
    }
    return closest;
  };

  const handleClick = (e: React.MouseEvent<HTMLCanvasElement>) => {
    const closest = findClosest(e);
    if (closest) {
      onSelectSystem(closest);
    }
  };

  const handleDoubleClick = (e: React.MouseEvent<HTMLCanvasElement>) => {
    const closest = findClosest(e);
    if (closest && onEnterSystem) {
      onEnterSystem(closest);
    }
  };

  return (
    <div className="galaxy-canvas-wrap">
      <canvas
        ref={canvasRef}
        onClick={handleClick}
        onDoubleClick={handleDoubleClick}
        className="galaxy-canvas"
      />
      <div className="map-hint">
        {selectedFleetId
          ? 'Fleet selected — Click a star to plot hyperlane burn · Double-click any star to enter System Orrery.'
          : 'Click a star to inspect · Double-click any star to enter its 3D-style Orbital Environment.'}
      </div>
    </div>
  );
};
