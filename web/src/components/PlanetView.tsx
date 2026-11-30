import React, { useEffect, useRef, useState } from 'react';
import { DistrictType, GalaxyState, Planet, StarSystem } from '../types';

interface Props {
  galaxy: GalaxyState;
  system: StarSystem;
  planet: Planet;
  playerEmpireId: number;
  onBackToSystem: () => void;
  onBackToGalaxy: () => void;
  onQueueDistrict: (planetId: number, district: DistrictType) => void;
  onColonize: (planetId: number) => void;
  onCommissionMind: (planetId: number) => void;
  onRepairPlanet: (planetId: number) => void;
}

const LOGICAL_W = 960;
const LOGICAL_H = 580;

interface SurfaceHit {
  x: number;
  y: number;
  r: number;
  label: string;
  detail: string;
  buildDistrict?: DistrictType;
}

const DISTRICT_META: Record<DistrictType, { icon: string; color: string; label: string; yieldDesc: string }> = {
  Generator: { icon: '⚡', color: '#facc15', label: 'Generator Grid', yieldDesc: '+8 Energy / day' },
  Mining: { icon: '⛏', color: '#94a3b8', label: 'Deep-Core Mine', yieldDesc: '+8 Minerals / day' },
  Agriculture: { icon: '🌿', color: '#4ade80', label: 'Agri-Domes', yieldDesc: '+8 Organics / day' },
  Foundry: { icon: '⚙', color: '#f97316', label: 'Alloy Foundry', yieldDesc: '+5 Alloys / day' },
  ResearchSpire: { icon: '🔬', color: '#38bdf8', label: 'Research Spire', yieldDesc: '+6 Research / day' },
  Habitation: { icon: '🏙', color: '#c084fc', label: 'Habitation Spire', yieldDesc: '+Stability & Pop Growth' },
};

export const PlanetView: React.FC<Props> = ({
  galaxy,
  system,
  planet,
  playerEmpireId,
  onBackToSystem,
  onBackToGalaxy,
  onQueueDistrict,
  onColonize,
  onCommissionMind,
  onRepairPlanet,
}) => {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const hitsRef = useRef<SurfaceHit[]>([]);
  const bgImgRef = useRef<{ src: string; img: HTMLImageElement; loaded: boolean }>({
    src: '',
    img: new Image(),
    loaded: false,
  });
  const [hover, setHover] = useState<{ x: number; y: number; label: string; detail: string } | null>(null);
  const [selectedBuild, setSelectedBuild] = useState<DistrictType>('ResearchSpire');

  const owner = planet.owner_id ? galaxy.empires.find((e) => e.id === planet.owner_id) : null;
  const isMine = planet.owner_id === playerEmpireId;
  const canColonize = planet.owner_id === null && system.owner_id === playerEmpireId;

  const vistaSrc = planet.is_orbital ? '/art/orbital_vista.jpg' : '/art/terrestrial_vista.jpg';
  useEffect(() => {
    if (bgImgRef.current.src !== vistaSrc) {
      const img = new Image();
      bgImgRef.current = { src: vistaSrc, img, loaded: false };
      img.onload = () => {
        if (bgImgRef.current.src === vistaSrc) {
          bgImgRef.current.loaded = true;
        }
      };
      img.src = vistaSrc;
    }
  }, [vistaSrc]);

  const stateRef = useRef({ planet, system, owner, isMine, selectedBuild });
  stateRef.current = { planet, system, owner, isMine, selectedBuild };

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
      const { planet: pl, system: sys, owner: own, isMine: mine, selectedBuild: selBuild } = stateRef.current;
      const hits: SurfaceHit[] = [];

      ctx.save();
      ctx.scale(dpr, dpr);

      // 1. Full-bleed Painterly World Oil Canvas Backdrop (or fallback sky gradient while loading)
      const bgAsset = bgImgRef.current;
      if (bgAsset.loaded && bgAsset.img.naturalWidth > 0) {
        // Cover-fit painting with subtle slow atmospheric breathing zoom
        const breath = 1.015 + Math.sin(t * 0.25) * 0.012;
        const iw = bgAsset.img.naturalWidth;
        const ih = bgAsset.img.naturalHeight;
        const scale = Math.max(LOGICAL_W / iw, LOGICAL_H / ih) * breath;
        const dw = iw * scale;
        const dh = ih * scale;
        ctx.drawImage(bgAsset.img, (LOGICAL_W - dw) / 2, (LOGICAL_H - dh) / 2, dw, dh);

        // Warm chiaroscuro painterly vignette + subtle lower mist so interactive astrolabe pads read crisply
        const vig = ctx.createRadialGradient(
          LOGICAL_W / 2,
          LOGICAL_H * 0.42,
          120,
          LOGICAL_W / 2,
          LOGICAL_H / 2,
          560,
        );
        vig.addColorStop(0, 'rgba(8, 12, 24, 0.08)');
        vig.addColorStop(0.75, 'rgba(6, 10, 20, 0.42)');
        vig.addColorStop(1, 'rgba(4, 6, 14, 0.78)');
        ctx.fillStyle = vig;
        ctx.fillRect(0, 0, LOGICAL_W, LOGICAL_H);

        const lowerShade = ctx.createLinearGradient(0, 290, 0, LOGICAL_H);
        lowerShade.addColorStop(0, 'rgba(6, 10, 20, 0.0)');
        lowerShade.addColorStop(0.55, 'rgba(6, 10, 20, 0.52)');
        lowerShade.addColorStop(1, 'rgba(4, 7, 15, 0.84)');
        ctx.fillStyle = lowerShade;
        ctx.fillRect(0, 290, LOGICAL_W, LOGICAL_H - 290);
      } else {
        const sky = ctx.createLinearGradient(0, 0, 0, LOGICAL_H);
        sky.addColorStop(0, '#040814');
        sky.addColorStop(0.5, '#0f2937');
        sky.addColorStop(1, '#081224');
        ctx.fillStyle = sky;
        ctx.fillRect(0, 0, LOGICAL_W, LOGICAL_H);
      }

      // Passing orbital shuttles in upper atmosphere
      for (let s = 0; s < 3; s++) {
        const px = ((t * (28 + s * 11) + s * 310) % (LOGICAL_W + 120)) - 60;
        const py = 115 + s * 24 + Math.sin(t + s) * 4;
        ctx.fillStyle = '#f3e8c8';
        ctx.fillRect(px, py, 7, 2);
        ctx.fillStyle = 'rgba(212, 180, 131, 0.4)';
        ctx.fillRect(px - 22, py, 22, 1.4);
      }

      // Delicate gilded astrolabe perspective grid over the lower foreground
      ctx.strokeStyle = 'rgba(212, 180, 131, 0.11)';
      ctx.lineWidth = 1;
      for (let y = 325; y < LOGICAL_H; y += 44) {
        ctx.beginPath();
        ctx.moveTo(0, y);
        ctx.lineTo(LOGICAL_W, y);
        ctx.stroke();
      }

      // 4. Capital City Skyline + Planetary Shield Dome
      const capX = LOGICAL_W / 2;
      const capY = 310;
      if (pl.owner_id !== null) {
        // City towers
        const towers = [-42, -26, -12, 0, 14, 28, 42];
        towers.forEach((dx, i) => {
          const th = 26 + ((i * 19 + Math.round(pl.population) * 4) % 34);
          ctx.fillStyle = i % 2 === 0 ? '#1e293b' : '#334155';
          ctx.fillRect(capX + dx - 6, capY - th, 12, th);
          ctx.fillStyle = own?.color ?? '#38bdf8';
          ctx.fillRect(capX + dx - 4, capY - th + 4, 8, 3);
          ctx.fillStyle = 'rgba(226, 232, 240, 0.65)';
          for (let wy = capY - th + 12; wy < capY - 4; wy += 7) {
            ctx.fillRect(capX + dx - 3, wy, 2, 3);
            ctx.fillRect(capX + dx + 1, wy, 2, 3);
          }
        });

        // Shimmering Planetary Shield Dome
        const shieldAlpha = 0.22 + 0.1 * Math.sin(t * 2.4);
        const domeGrad = ctx.createRadialGradient(capX, capY, 20, capX, capY, 82);
        domeGrad.addColorStop(0, 'rgba(56, 189, 248, 0.03)');
        domeGrad.addColorStop(0.85, `rgba(56, 189, 248, ${shieldAlpha})`);
        domeGrad.addColorStop(1, 'rgba(125, 211, 252, 0.55)');
        ctx.fillStyle = domeGrad;
        ctx.beginPath();
        ctx.arc(capX, capY, 82, Math.PI, 0);
        ctx.closePath();
        ctx.fill();

        ctx.strokeStyle = 'rgba(125, 211, 252, 0.7)';
        ctx.lineWidth = 1.6;
        ctx.beginPath();
        ctx.arc(capX, capY, 82, Math.PI, 0);
        ctx.stroke();

        hits.push({
          x: capX,
          y: capY - 26,
          r: 52,
          label: `${pl.name} Capital & Shield Dome`,
          detail: `Pop ${pl.population.toFixed(1)} · Stability ${Math.round(pl.stability)}% · Governor: ${pl.governor} · ${pl.supply_connected ? 'Supply Connected' : 'BLOCKADED (-35%)'}`,
        });
      }

      // 5. Named Hub Mind Monolith (floating over capital if commissioned!)
      if (pl.mind_name) {
        const mx = capX;
        const my = 188 + Math.sin(t * 1.8) * 6;
        const halo = ctx.createRadialGradient(mx, my, 4, mx, my, 38);
        halo.addColorStop(0, '#f5d0fe');
        halo.addColorStop(0.45, 'rgba(192, 132, 252, 0.55)');
        halo.addColorStop(1, 'rgba(0,0,0,0)');
        ctx.fillStyle = halo;
        ctx.beginPath();
        ctx.arc(mx, my, 38, 0, Math.PI * 2);
        ctx.fill();

        ctx.fillStyle = '#e879f9';
        ctx.beginPath();
        ctx.moveTo(mx, my - 14);
        ctx.lineTo(mx + 12, my);
        ctx.lineTo(mx, my + 14);
        ctx.lineTo(mx - 12, my);
        ctx.closePath();
        ctx.fill();

        ctx.fillStyle = '#f5d0fe';
        ctx.font = '700 10.5px ui-monospace, monospace';
        ctx.textAlign = 'center';
        ctx.fillText(`🧠 HUB MIND: ${pl.mind_name}`, mx, my - 20);

        hits.push({
          x: mx,
          y: my,
          r: 22,
          label: `Named Hub Mind: ${pl.mind_name}`,
          detail: 'Half Empire Sprawl (+5 instead of +10) · +20% Research & Unity output',
        });
      }

      // 6. Interactive District Pads (built districts + buildable slots)
      const builtTypes: DistrictType[] = [
        ...Array(pl.districts.Generator ?? 0).fill('Generator'),
        ...Array(pl.districts.Mining ?? 0).fill('Mining'),
        ...Array(pl.districts.Agriculture ?? 0).fill('Agriculture'),
        ...Array(pl.districts.Foundry ?? 0).fill('Foundry'),
        ...Array(pl.districts.ResearchSpire ?? 0).fill('ResearchSpire'),
        ...Array(pl.districts.Habitation ?? 0).fill('Habitation'),
      ];
      const maxPads = Math.min(10, Math.max(pl.max_districts, builtTypes.length));
      const padCoords: [number, number][] = [
        [150, 365], [275, 365], [685, 365], [810, 365],
        [120, 455], [260, 455], [405, 455], [555, 455], [700, 455], [840, 455],
      ];

      for (let i = 0; i < maxPads; i++) {
        const [px, py] = padCoords[i];
        const built = builtTypes[i];

        if (built) {
          const meta = DISTRICT_META[built];
          // Hexagonal / isometric pad
          ctx.fillStyle = 'rgba(15, 23, 42, 0.88)';
          ctx.strokeStyle = meta.color;
          ctx.lineWidth = 2;
          ctx.beginPath();
          ctx.ellipse(px, py, 36, 18, 0, 0, Math.PI * 2);
          ctx.fill();
          ctx.stroke();

          ctx.fillStyle = meta.color;
          ctx.font = '700 16px system-ui';
          ctx.textAlign = 'center';
          ctx.fillText(meta.icon, px, py + 4);

          ctx.fillStyle = '#e2e8f0';
          ctx.font = '600 9.5px Inter, system-ui, sans-serif';
          ctx.fillText(meta.label, px, py + 30);

          hits.push({
            x: px,
            y: py,
            r: 32,
            label: meta.label,
            detail: `Operational district · ${meta.yieldDesc}`,
          });
        } else if (mine) {
          // Empty buildable slot!
          ctx.fillStyle = 'rgba(15, 23, 42, 0.45)';
          ctx.strokeStyle = 'rgba(148, 163, 184, 0.35)';
          ctx.setLineDash([4, 4]);
          ctx.lineWidth = 1.4;
          ctx.beginPath();
          ctx.ellipse(px, py, 34, 16, 0, 0, Math.PI * 2);
          ctx.fill();
          ctx.stroke();
          ctx.setLineDash([]);

          ctx.fillStyle = 'rgba(148, 163, 184, 0.8)';
          ctx.font = '600 9.5px ui-monospace, monospace';
          ctx.textAlign = 'center';
          ctx.fillText(`+ Build ${DISTRICT_META[selBuild].icon}`, px, py + 4);

          hits.push({
            x: px,
            y: py,
            r: 30,
            label: `Empty Sector — Construct ${DISTRICT_META[selBuild].label}`,
            detail: `Click to queue ${DISTRICT_META[selBuild].label} (${DISTRICT_META[selBuild].yieldDesc})`,
            buildDistrict: selBuild,
          });
        }
      }

      // 7. Devastation Craters if bombed
      if (pl.devastation > 0) {
        const count = Math.ceil(pl.devastation / 20);
        for (let c = 0; c < count; c++) {
          const cx = 190 + c * 145;
          const cy = 320 + (c % 2) * 28;
          const glow = ctx.createRadialGradient(cx, cy, 2, cx, cy, 18);
          glow.addColorStop(0, 'rgba(249, 115, 22, 0.85)');
          glow.addColorStop(0.5, 'rgba(239, 68, 68, 0.35)');
          glow.addColorStop(1, 'rgba(0,0,0,0)');
          ctx.fillStyle = glow;
          ctx.beginPath();
          ctx.arc(cx, cy, 18, 0, Math.PI * 2);
          ctx.fill();
        }
      }

      ctx.restore();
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

  const handleMouseMove = (e: React.MouseEvent<HTMLCanvasElement>) => {
    const pt = toLogical(e);
    const h = hitsRef.current.find((item) => Math.hypot(item.x - pt.x, item.y - pt.y) <= item.r);
    setHover(h ? { x: pt.x, y: pt.y, label: h.label, detail: h.detail } : null);
  };

  const handleClick = (e: React.MouseEvent<HTMLCanvasElement>) => {
    const pt = toLogical(e);
    const h = hitsRef.current.find((item) => Math.hypot(item.x - pt.x, item.y - pt.y) <= item.r);
    if (h?.buildDistrict) {
      onQueueDistrict(planet.id, h.buildDistrict);
    }
  };

  return (
    <div style={{ position: 'relative', width: '100%', height: '100%' }}>
      <canvas
        ref={canvasRef}
        className="galaxy-canvas"
        style={{ cursor: hover ? 'pointer' : 'default' }}
        onMouseMove={handleMouseMove}
        onClick={handleClick}
        onMouseLeave={() => setHover(null)}
      />

      {/* Bottom Interactive Surface Bar */}
      <div
        style={{
          position: 'absolute',
          bottom: 12,
          left: 12,
          right: 12,
          display: 'flex',
          flexWrap: 'wrap',
          gap: 6,
          alignItems: 'center',
          justifyContent: 'space-between',
          background: 'rgba(10, 15, 30, 0.86)',
          border: '1px solid rgba(56, 189, 248, 0.35)',
          borderRadius: 8,
          padding: '6px 10px',
          fontSize: 12,
        }}
      >
        <div style={{ display: 'flex', gap: 6, alignItems: 'center' }}>
          <button className="btn-ghost" onClick={onBackToSystem}>
            ← Orbit ({system.name})
          </button>
          <button className="btn-ghost" onClick={onBackToGalaxy}>
            🌌 Galaxy
          </button>
          <span className="small" style={{ color: '#e2e8f0' }}>
            Pop <strong>{planet.population.toFixed(1)}</strong> · Stability{' '}
            <strong>{Math.round(planet.stability)}%</strong>
            {planet.devastation > 0 && (
              <span style={{ color: '#f97316' }}> · Devastation {Math.round(planet.devastation)}%</span>
            )}
          </span>
        </div>

        <div style={{ display: 'flex', gap: 6, alignItems: 'center' }}>
          {canColonize && (
            <button className="btn-primary" onClick={() => onColonize(planet.id)}>
              🚀 Colonize World
            </button>
          )}
          {isMine && (
            <>
              <span className="muted small">Build Brush:</span>
              {(['Generator', 'Mining', 'Agriculture', 'Foundry', 'ResearchSpire', 'Habitation'] as DistrictType[]).map((dt) => (
                <button
                  key={dt}
                  className={selectedBuild === dt ? 'btn-primary' : 'btn-ghost'}
                  onClick={() => setSelectedBuild(dt)}
                  title={DISTRICT_META[dt].yieldDesc}
                >
                  {DISTRICT_META[dt].icon} {dt === 'ResearchSpire' ? 'Spire' : dt === 'Agriculture' ? 'Agri' : dt === 'Habitation' ? 'Hab' : dt}
                </button>
              ))}
              {!planet.mind_name && (
                <button className="btn-secondary" onClick={() => onCommissionMind(planet.id)}>
                  🧠 Commission Mind
                </button>
              )}
              {planet.devastation > 0 && (
                <button className="btn-secondary" onClick={() => onRepairPlanet(planet.id)}>
                  🔧 Repair
                </button>
              )}
            </>
          )}
        </div>
      </div>

      {hover && (
        <div
          style={{
            position: 'absolute',
            left: Math.min(hover.x + 14, 650),
            top: Math.max(hover.y - 46, 10),
            pointerEvents: 'none',
            background: 'rgba(8, 13, 26, 0.92)',
            border: '1px solid rgba(56, 189, 248, 0.5)',
            borderRadius: 8,
            padding: '6px 10px',
            maxWidth: 290,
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
