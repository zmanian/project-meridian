import React, { useEffect, useRef, useState } from 'react';
import { GalaxyState, Planet, StarSystem } from '../types';

interface Props {
  galaxy: GalaxyState;
  system: StarSystem;
  selectedFleetId: number | null;
  onBackToGalaxy: () => void;
  onJumpSystem: (system: StarSystem) => void;
  onEnterPlanet: (planet: Planet) => void;
  onSelectFleet: (fleetId: number) => void;
}

const LOGICAL_W = 960;
const LOGICAL_H = 580;

const STARS = Array.from({ length: 180 }, (_, i) => {
  const s1 = Math.sin(i * 19.19) * 43758.5453;
  const s2 = Math.sin(i * 63.71) * 43758.5453;
  return {
    x: (s1 - Math.floor(s1)) * LOGICAL_W,
    y: (s2 - Math.floor(s2)) * LOGICAL_H,
    r: i % 9 === 0 ? 1.6 : i % 3 === 0 ? 1.0 : 0.6,
    phase: i * 0.85,
  };
});

interface HitTarget {
  x: number;
  y: number;
  r: number;
  kind: 'planet' | 'body' | 'fleet' | 'gate' | 'starbase' | 'star';
  label: string;
  detail: string;
  planet?: Planet;
  system?: StarSystem;
  fleetId?: number;
}

export const SystemView: React.FC<Props> = ({
  galaxy,
  system,
  selectedFleetId,
  onBackToGalaxy,
  onJumpSystem,
  onEnterPlanet,
  onSelectFleet,
}) => {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const hitsRef = useRef<HitTarget[]>([]);
  const [hover, setHover] = useState<{ x: number; y: number; label: string; detail: string } | null>(null);
  const [zoom, setZoom] = useState(1);
  const [pan, setPan] = useState({ x: 0, y: 0 });
  const dragRef = useRef<{ active: boolean; sx: number; sy: number; px: number; py: number; moved: boolean }>({
    active: false,
    sx: 0,
    sy: 0,
    px: 0,
    py: 0,
    moved: false,
  });

  const stateRef = useRef({ galaxy, system, selectedFleetId, zoom, pan });
  stateRef.current = { galaxy, system, selectedFleetId, zoom, pan };

  // Reset camera when switching systems
  useEffect(() => {
    setZoom(1);
    setPan({ x: 0, y: 0 });
    setHover(null);
  }, [system.id]);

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
      const { galaxy: g, system: sys, selectedFleetId: selFleet, zoom: z, pan: p } = stateRef.current;
      const hits: HitTarget[] = [];

      ctx.save();
      ctx.scale(dpr, dpr);

      // Deep space background tinted by star class
      const starColors: Record<string, { core: string; mid: string; glow: string; bg: string }> = {
        RedDwarf: { core: '#ffe4e6', mid: '#f43f5e', glow: 'rgba(244, 63, 94, 0.35)', bg: '#160910' },
        YellowMainSequence: { core: '#fef9c3', mid: '#facc15', glow: 'rgba(250, 204, 21, 0.32)', bg: '#12120a' },
        BlueGiant: { core: '#e0f2fe', mid: '#38bdf8', glow: 'rgba(56, 189, 248, 0.38)', bg: '#071324' },
        NeutronStar: { core: '#f3e8ff', mid: '#c084fc', glow: 'rgba(192, 132, 252, 0.42)', bg: '#110722' },
      };
      const sc = starColors[sys.layout.star_class] ?? starColors.YellowMainSequence;

      const bg = ctx.createRadialGradient(LOGICAL_W / 2, LOGICAL_H / 2, 30, LOGICAL_W / 2, LOGICAL_H / 2, 560);
      bg.addColorStop(0, sc.bg);
      bg.addColorStop(0.65, '#060a14');
      bg.addColorStop(1, '#020409');
      ctx.fillStyle = bg;
      ctx.fillRect(0, 0, LOGICAL_W, LOGICAL_H);

      // Twinkling background stars
      for (const s of STARS) {
        ctx.globalAlpha = 0.25 + 0.55 * Math.abs(Math.sin(t * 0.8 + s.phase));
        ctx.fillStyle = '#e2e8f0';
        ctx.beginPath();
        ctx.arc(s.x, s.y, s.r, 0, Math.PI * 2);
        ctx.fill();
      }
      ctx.globalAlpha = 1;

      // Apply interactive camera pan & zoom around center
      const cx = LOGICAL_W / 2 + p.x;
      const cy = LOGICAL_H / 2 + p.y;
      ctx.save();
      ctx.translate(cx, cy);
      ctx.scale(z, z);

      const numRings = sys.layout.num_rings;
      const baseRadius = 82;
      const ringStep = numRings === 4 ? 50 : 64;

      // 1. Gilded astrolabe orbital rings with drift indicators
      for (let rIdx = 0; rIdx < numRings; rIdx++) {
        const rad = baseRadius + rIdx * ringStep;
        const drift = sys.layout.ring_drifts[rIdx] ?? 0;

        ctx.strokeStyle = drift >= 2 ? 'rgba(212, 180, 131, 0.34)' : 'rgba(212, 180, 131, 0.18)';
        ctx.lineWidth = 1.15;
        ctx.setLineDash(drift === 0 ? [3, 6] : []);
        ctx.beginPath();
        ctx.arc(0, 0, rad, 0, Math.PI * 2);
        ctx.stroke();
        ctx.setLineDash([]);

        // Ring label on top
        ctx.fillStyle = 'rgba(212, 180, 131, 0.65)';
        ctx.font = '600 9px Cinzel, Georgia, serif';
        ctx.textAlign = 'center';
        ctx.fillText(`ORBIT ${rIdx + 1} · DRIFT +${drift}`, 0, -rad - 5);
      }

      // 2. Central Star + animated corona / pulsar jets
      const starRad = sys.layout.star_class === 'BlueGiant' ? 38 : sys.layout.star_class === 'NeutronStar' ? 20 : 30;
      const corona = ctx.createRadialGradient(0, 0, starRad * 0.3, 0, 0, starRad * 2.5);
      corona.addColorStop(0, sc.core);
      corona.addColorStop(0.4, sc.mid);
      corona.addColorStop(0.75, sc.glow);
      corona.addColorStop(1, 'rgba(0,0,0,0)');
      ctx.fillStyle = corona;
      ctx.beginPath();
      ctx.arc(0, 0, starRad * 2.5, 0, Math.PI * 2);
      ctx.fill();

      if (sys.layout.star_class === 'NeutronStar') {
        ctx.save();
        ctx.rotate(t * 2.2);
        const jetGrad = ctx.createLinearGradient(-110, 0, 110, 0);
        jetGrad.addColorStop(0, 'rgba(192,132,252,0)');
        jetGrad.addColorStop(0.5, 'rgba(233,213,255,0.75)');
        jetGrad.addColorStop(1, 'rgba(192,132,252,0)');
        ctx.strokeStyle = jetGrad;
        ctx.lineWidth = 4;
        ctx.beginPath();
        ctx.moveTo(-110, 0);
        ctx.lineTo(110, 0);
        ctx.stroke();
        ctx.restore();
      }

      ctx.fillStyle = sc.core;
      ctx.beginPath();
      ctx.arc(0, 0, starRad * 0.72, 0, Math.PI * 2);
      ctx.fill();

      hits.push({
        x: cx,
        y: cy,
        r: starRad * z,
        kind: 'star',
        label: `${sys.name} (${sys.layout.star_class})`,
        detail: `Zone: ${sys.zone}${sys.has_exotics ? ' · Exotic Matter Deposit' : ''}`,
      });

      // 3. System Planets (owned/colonizable) mapped onto orbital bodies
      const sysPlanets = g.planets.filter((pl) => pl.system_id === sys.id && !pl.is_orbital);
      const cultureOrbitals = g.planets.filter((pl) => pl.system_id === sys.id && pl.is_orbital);

      sys.layout.bodies.forEach((body, idx) => {
        const rad = baseRadius + body.ring * ringStep;
        const drift = sys.layout.ring_drifts[body.ring] ?? 0;
        const speed = 0.08 + drift * 0.07;
        const baseAngle = (body.sector / 8) * Math.PI * 2;
        const angle = baseAngle + t * speed;
        const bx = Math.cos(angle) * rad;
        const by = Math.sin(angle) * rad;

        const linkedPlanet = sysPlanets[idx];
        const owner = linkedPlanet?.owner_id
          ? g.empires.find((e) => e.id === linkedPlanet.owner_id)
          : null;

        const bodyR = body.kind === 'GasGiant' ? 16 : body.kind === 'Terrestrial' ? 12 : 9;

        // Gas giant planetary ring
        if (body.kind === 'GasGiant') {
          ctx.save();
          ctx.translate(bx, by);
          ctx.rotate(-0.35);
          ctx.strokeStyle = 'rgba(251, 191, 36, 0.55)';
          ctx.lineWidth = 2.2;
          ctx.beginPath();
          ctx.ellipse(0, 0, bodyR * 1.85, bodyR * 0.55, 0, 0, Math.PI * 2);
          ctx.stroke();
          ctx.restore();
        }

        // Planet sphere with lit gradient
        const pGrad = ctx.createRadialGradient(bx - bodyR * 0.35, by - bodyR * 0.35, 2, bx, by, bodyR);
        pGrad.addColorStop(0, '#ffffff');
        pGrad.addColorStop(0.35, body.color);
        pGrad.addColorStop(1, '#0f172a');
        ctx.fillStyle = pGrad;
        ctx.beginPath();
        ctx.arc(bx, by, bodyR, 0, Math.PI * 2);
        ctx.fill();

        // Owner ring + Hub Mind halo
        if (owner) {
          ctx.strokeStyle = owner.color;
          ctx.lineWidth = 2;
          ctx.beginPath();
          ctx.arc(bx, by, bodyR + 4, 0, Math.PI * 2);
          ctx.stroke();
        }
        if (linkedPlanet?.mind_name) {
          ctx.strokeStyle = 'rgba(192, 132, 252, 0.85)';
          ctx.lineWidth = 1.5;
          ctx.setLineDash([3, 3]);
          ctx.beginPath();
          ctx.arc(bx, by, bodyR + 8, 0, Math.PI * 2);
          ctx.stroke();
          ctx.setLineDash([]);
        }

        // Orbiting moons
        for (let m = 0; m < body.moons; m++) {
          const mAngle = t * (0.9 + m * 0.35) + (m * Math.PI * 2) / Math.max(1, body.moons);
          const mDist = bodyR + 9 + m * 4.5;
          const mx = bx + Math.cos(mAngle) * mDist;
          const my = by + Math.sin(mAngle) * mDist;
          ctx.fillStyle = '#cbd5e1';
          ctx.beginPath();
          ctx.arc(mx, my, 2.3, 0, Math.PI * 2);
          ctx.fill();
        }

        // Label
        ctx.fillStyle = linkedPlanet ? '#f8fafc' : '#94a3b8';
        ctx.font = linkedPlanet ? '700 10.5px Inter, system-ui, sans-serif' : '500 9.5px Inter, system-ui, sans-serif';
        ctx.textAlign = 'center';
        ctx.fillText(linkedPlanet ? linkedPlanet.name : body.name, bx, by + bodyR + 18);
        if (linkedPlanet) {
          ctx.fillStyle = owner ? owner.color : '#38bdf8';
          ctx.font = '600 8.5px ui-monospace, monospace';
          ctx.fillText(
            owner ? `${owner.name.split(' ')[0]} · Click to Land` : 'HABITABLE · Click to Inspect',
            bx,
            by + bodyR + 29,
          );
        }

        const screenX = cx + bx * z;
        const screenY = cy + by * z;
        hits.push({
          x: screenX,
          y: screenY,
          r: (bodyR + 10) * z,
          kind: linkedPlanet ? 'planet' : 'body',
          label: linkedPlanet ? linkedPlanet.name : body.name,
          detail: linkedPlanet
            ? `${body.kind} · Pop ${linkedPlanet.population.toFixed(1)} · Stability ${Math.round(linkedPlanet.stability)}%${linkedPlanet.mind_name ? ` · Hub Mind: ${linkedPlanet.mind_name}` : ''} (Click to explore surface)`
            : `${body.kind} · ${body.moons} moon${body.moons === 1 ? '' : 's'}${body.kind === 'GasGiant' || body.moons >= 2 ? ' · Gravity Slingshot (1 Δv)' : ''}`,
          planet: linkedPlanet,
        });
      });

      // 4. Culture Orbital Ring Habitat (if constructed in this system!)
      cultureOrbitals.forEach((orb, idx) => {
        const rad = baseRadius + (numRings - 1) * ringStep + 18;
        const angle = -Math.PI * 0.25 + idx * 0.5 + t * 0.05;
        const ox = Math.cos(angle) * rad;
        const oy = Math.sin(angle) * rad;
        const owner = orb.owner_id ? g.empires.find((e) => e.id === orb.owner_id) : null;

        ctx.save();
        ctx.translate(ox, oy);
        ctx.rotate(t * 0.3);
        ctx.strokeStyle = '#c084fc';
        ctx.lineWidth = 3;
        ctx.beginPath();
        ctx.arc(0, 0, 14, 0, Math.PI * 2);
        ctx.stroke();
        ctx.strokeStyle = '#38bdf8';
        ctx.lineWidth = 1.2;
        ctx.beginPath();
        ctx.arc(0, 0, 10, 0, Math.PI * 2);
        ctx.stroke();
        ctx.restore();

        ctx.fillStyle = '#e9d5ff';
        ctx.font = '700 10px Inter, system-ui, sans-serif';
        ctx.textAlign = 'center';
        ctx.fillText(`⭕ ${orb.name}`, ox, oy + 26);

        hits.push({
          x: cx + ox * z,
          y: cy + oy * z,
          r: 18 * z,
          kind: 'planet',
          label: `Culture Orbital: ${orb.name}`,
          detail: `${owner?.name ?? 'Unclaimed'} · Pop ${orb.population.toFixed(1)} · Click to inspect interior`,
          planet: orb,
        });
      });

      // 5. Starbase Citadel / Starport / Outpost
      if (sys.owner_id !== null) {
        const owner = g.empires.find((e) => e.id === sys.owner_id);
        const sbAngle = Math.PI * 0.72;
        const sbRad = baseRadius + ringStep * 0.55;
        const sx = Math.cos(sbAngle) * sbRad;
        const sy = Math.sin(sbAngle) * sbRad;
        const sbSize = sys.starbase === 'CitadelBastion' ? 12 : sys.starbase === 'Starport' ? 9 : 6;

        ctx.save();
        ctx.translate(sx, sy);
        ctx.rotate(t * 0.2);
        ctx.fillStyle = owner?.color ?? '#38bdf8';
        ctx.strokeStyle = '#f8fafc';
        ctx.lineWidth = 1.5;
        ctx.beginPath();
        for (let i = 0; i < 6; i++) {
          const a = (i / 6) * Math.PI * 2;
          const r = i % 2 === 0 ? sbSize : sbSize * 0.6;
          if (i === 0) ctx.moveTo(Math.cos(a) * r, Math.sin(a) * r);
          else ctx.lineTo(Math.cos(a) * r, Math.sin(a) * r);
        }
        ctx.closePath();
        ctx.fill();
        ctx.stroke();
        ctx.restore();

        ctx.fillStyle = '#e2e8f0';
        ctx.font = '600 9.5px ui-monospace, monospace';
        ctx.textAlign = 'center';
        ctx.fillText(`🛡️ ${sys.starbase}`, sx, sy + sbSize + 13);

        hits.push({
          x: cx + sx * z,
          y: cy + sy * z,
          r: (sbSize + 8) * z,
          kind: 'starbase',
          label: `${sys.name} ${sys.starbase}`,
          detail: `Controlled by ${owner?.name ?? 'Unknown'}`,
        });
      }

      // 6. Stationed Fleets in orbit
      const sysFleets = g.fleets.filter((f) => f.system_id === sys.id);
      sysFleets.forEach((fleet, idx) => {
        const owner = g.empires.find((e) => e.id === fleet.owner_id);
        const fAngle = -Math.PI * 0.65 + idx * 0.35;
        const fRad = baseRadius + ringStep * (numRings - 1.35);
        const fx = Math.cos(fAngle) * fRad;
        const fy = Math.sin(fAngle) * fRad;
        const isSel = fleet.id === selFleet;

        ctx.save();
        ctx.translate(fx, fy);
        if (isSel) {
          ctx.strokeStyle = '#38bdf8';
          ctx.lineWidth = 1.8;
          ctx.beginPath();
          ctx.arc(0, 0, 16, 0, Math.PI * 2);
          ctx.stroke();
        }
        ctx.fillStyle = owner?.color ?? '#38bdf8';
        ctx.beginPath();
        ctx.moveTo(10, 0);
        ctx.lineTo(-7, -6);
        ctx.lineTo(-4, 0);
        ctx.lineTo(-7, 6);
        ctx.closePath();
        ctx.fill();
        ctx.strokeStyle = '#ffffff';
        ctx.lineWidth = 1;
        ctx.stroke();
        ctx.restore();

        ctx.fillStyle = isSel ? '#38bdf8' : '#e2e8f0';
        ctx.font = '700 9.5px Inter, system-ui, sans-serif';
        ctx.textAlign = 'center';
        ctx.fillText(`${fleet.name} (${fleet.units.length})`, fx, fy + 22);

        hits.push({
          x: cx + fx * z,
          y: cy + fy * z,
          r: 18 * z,
          kind: 'fleet',
          label: `${fleet.name} (${fleet.units.length} ships)`,
          detail: `${owner?.name ?? 'Fleet'} · ${fleet.units.join(', ')}`,
          fleetId: fleet.id,
        });
      });

      // 7. Outer Rim Hyperlane Jump Gates (click to browse neighboring star systems!)
      const gateRad = baseRadius + (numRings - 1) * ringStep + 46;
      const sysById = new Map(g.systems.map((s) => [s.id, s]));
      sys.hyperlanes.forEach((nbrId) => {
        const nbr = sysById.get(nbrId);
        if (!nbr || nbr.hidden_until_precursor) return;
        const ang = Math.atan2(nbr.y - sys.y, nbr.x - sys.x);
        const gx = Math.cos(ang) * gateRad;
        const gy = Math.sin(ang) * gateRad;

        ctx.strokeStyle = 'rgba(56, 189, 248, 0.55)';
        ctx.lineWidth = 2;
        ctx.beginPath();
        ctx.arc(gx, gy, 10, 0, Math.PI * 2);
        ctx.stroke();

        ctx.fillStyle = '#38bdf8';
        ctx.beginPath();
        ctx.arc(gx, gy, 4, 0, Math.PI * 2);
        ctx.fill();

        ctx.fillStyle = '#7dd3fc';
        ctx.font = '600 9.5px ui-monospace, monospace';
        ctx.textAlign = 'center';
        ctx.fillText(`⇢ ${nbr.name}`, gx, gy + 21);

        hits.push({
          x: cx + gx * z,
          y: cy + gy * z,
          r: 16 * z,
          kind: 'gate',
          label: `Hyperlane Jump → ${nbr.name}`,
          detail: `Click to jump camera into ${nbr.name} (${nbr.layout.star_class})`,
          system: nbr,
        });
      });

      ctx.restore(); // end pan/zoom
      ctx.restore(); // end dpr

      hitsRef.current = hits;
      rafId = requestAnimationFrame(render);
    };

    rafId = requestAnimationFrame(render);
    return () => cancelAnimationFrame(rafId);
  }, []);

  const toLogical = (e: React.MouseEvent<HTMLCanvasElement>) => {
    const rect = e.currentTarget.getBoundingClientRect();
    return {
      x: ((e.clientX - rect.left) / rect.width) * LOGICAL_W,
      y: ((e.clientY - rect.top) / rect.height) * LOGICAL_H,
    };
  };

  const findHit = (x: number, y: number) =>
    hitsRef.current.find((h) => Math.hypot(h.x - x, h.y - y) <= Math.max(h.r, 14));

  const handleMouseMove = (e: React.MouseEvent<HTMLCanvasElement>) => {
    const pt = toLogical(e);
    if (dragRef.current.active) {
      const dx = pt.x - dragRef.current.sx;
      const dy = pt.y - dragRef.current.sy;
      if (Math.hypot(dx, dy) > 4) dragRef.current.moved = true;
      setPan({ x: dragRef.current.px + dx, y: dragRef.current.py + dy });
      return;
    }
    const h = findHit(pt.x, pt.y);
    setHover(h ? { x: pt.x, y: pt.y, label: h.label, detail: h.detail } : null);
  };

  const handleMouseDown = (e: React.MouseEvent<HTMLCanvasElement>) => {
    const pt = toLogical(e);
    dragRef.current = { active: true, sx: pt.x, sy: pt.y, px: pan.x, py: pan.y, moved: false };
  };

  const handleMouseUp = (e: React.MouseEvent<HTMLCanvasElement>) => {
    const wasDrag = dragRef.current.moved;
    dragRef.current.active = false;
    if (wasDrag) return;
    const pt = toLogical(e);
    const h = findHit(pt.x, pt.y);
    if (!h) return;
    if (h.kind === 'planet' && h.planet) {
      onEnterPlanet(h.planet);
    } else if (h.kind === 'gate' && h.system) {
      onJumpSystem(h.system);
    } else if (h.kind === 'fleet' && h.fleetId !== undefined) {
      onSelectFleet(h.fleetId);
    }
  };

  const handleWheel = (e: React.WheelEvent<HTMLCanvasElement>) => {
    e.preventDefault();
    const factor = e.deltaY < 0 ? 1.12 : 0.89;
    setZoom((prev) => Math.min(2.4, Math.max(0.65, prev * factor)));
  };

  return (
    <div style={{ position: 'relative', width: '100%', height: '100%' }}>
      <canvas
        ref={canvasRef}
        className="galaxy-canvas"
        style={{ cursor: hover ? 'pointer' : dragRef.current.active ? 'grabbing' : 'grab' }}
        onMouseMove={handleMouseMove}
        onMouseDown={handleMouseDown}
        onMouseUp={handleMouseUp}
        onMouseLeave={() => {
          dragRef.current.active = false;
          setHover(null);
        }}
        onWheel={handleWheel}
      />
      <div
        style={{
          position: 'absolute',
          bottom: 12,
          left: 12,
          display: 'flex',
          gap: 6,
          alignItems: 'center',
          background: 'rgba(10, 15, 30, 0.82)',
          border: '1px solid rgba(56, 189, 248, 0.35)',
          borderRadius: 8,
          padding: '5px 10px',
          fontSize: 12,
        }}
      >
        <button className="btn-ghost" onClick={onBackToGalaxy}>
          ← Galaxy Map
        </button>
        <button className="btn-ghost" onClick={() => setZoom((z) => Math.min(2.4, z * 1.2))}>
          ＋
        </button>
        <button className="btn-ghost" onClick={() => setZoom((z) => Math.max(0.65, z * 0.82))}>
          －
        </button>
        <button
          className="btn-ghost"
          onClick={() => {
            setZoom(1);
            setPan({ x: 0, y: 0 });
          }}
        >
          Reset View
        </button>
        <span className="muted small">Drag to pan · Scroll to zoom · Click planet to land · Click ⇢ gate to jump</span>
      </div>
      {hover && (
        <div
          style={{
            position: 'absolute',
            left: Math.min(hover.x + 14, 660),
            top: Math.max(hover.y - 46, 10),
            pointerEvents: 'none',
            background: 'rgba(8, 13, 26, 0.92)',
            border: '1px solid rgba(56, 189, 248, 0.5)',
            borderRadius: 8,
            padding: '6px 10px',
            maxWidth: 280,
            fontSize: 12,
          }}
        >
          <div style={{ fontWeight: 700, color: '#f8fafc' }}>{hover.label}</div>
          <div className="muted small">{hover.detail}</div>
        </div>
      )}
    </div>
  );
};
