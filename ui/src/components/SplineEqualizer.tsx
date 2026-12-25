import { useRef, useState } from "react";
import { Waves, RotateCcw } from "lucide-react";
import { EQ_BAND_LABELS, type EqState } from "../lib/playerApi";

interface SplineEqualizerProps {
  eq: EqState;
  onChange: (next: EqState) => void;
}

const PRESETS: readonly {
  id: string;
  label: string;
  gains: number[];
  underwater: boolean;
  cutoff?: number;
}[] = [
  { id: "flat", label: "Flat", gains: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0], underwater: false },
  {
    id: "underwater",
    label: "Underwater",
    gains: [4.5, 4, 2.5, 0, -3.5, -7, -10, -11.5, -12, -12],
    underwater: true,
    cutoff: 420,
  },
  {
    id: "bass-boost",
    label: "Bass Boost",
    gains: [7, 6.5, 4.5, 2, 0, -0.5, 0, 1, 1.5, 1],
    underwater: false,
  },
  {
    id: "vocal",
    label: "Vocal Crystal",
    gains: [-2, -1.5, -0.5, 1.5, 3.5, 4.5, 3.5, 2, 1, 0.5],
    underwater: false,
  },
  {
    id: "late-night",
    label: "Late Night",
    gains: [3, 2, 1, -1, -2, -1.5, -2.5, -3.5, -4, -5],
    underwater: false,
  },
  {
    id: "electronic",
    label: "Electronic",
    gains: [6, 5, 2, -1, -2, 0, 2.5, 4, 5, 4.5],
    underwater: false,
  },
];

const SVG_W = 680;
const SVG_H = 220;
const PAD_X = 34;
const PAD_Y = 24;

function buildSmoothPath(pts: { x: number; y: number }[]): string {
  if (pts.length === 0) return "";
  let d = `M ${pts[0].x.toFixed(1)} ${pts[0].y.toFixed(1)}`;
  for (let i = 0; i < pts.length - 1; i++) {
    const p0 = pts[Math.max(0, i - 1)];
    const p1 = pts[i];
    const p2 = pts[i + 1];
    const p3 = pts[Math.min(pts.length - 1, i + 2)];
    const cp1x = p1.x + (p2.x - p0.x) / 6;
    const cp1y = p1.y + (p2.y - p0.y) / 6;
    const cp2x = p2.x - (p3.x - p1.x) / 6;
    const cp2y = p2.y - (p3.y - p1.y) / 6;
    d += ` C ${cp1x.toFixed(1)} ${cp1y.toFixed(1)}, ${cp2x.toFixed(1)} ${cp2y.toFixed(1)}, ${p2.x.toFixed(1)} ${p2.y.toFixed(1)}`;
  }
  return d;
}

export function SplineEqualizer({ eq, onChange }: SplineEqualizerProps) {
  const svgRef = useRef<SVGSVGElement | null>(null);
  const [dragIdx, setDragIdx] = useState<number | null>(null);

  const innerW = SVG_W - PAD_X * 2;
  const innerH = SVG_H - PAD_Y * 2;
  const midY = PAD_Y + innerH / 2;

  const gainToY = (db: number) =>
    PAD_Y + ((12 - Math.max(-12, Math.min(12, db))) / 24) * innerH;
  const yToGain = (y: number) => {
    const raw = 12 - ((y - PAD_Y) / innerH) * 24;
    return Math.round(Math.max(-12, Math.min(12, raw)) * 2) / 2;
  };

  const points = eq.gains_db.map((g, i) => ({
    x: PAD_X + (i / 9) * innerW,
    y: gainToY(g),
    db: g,
  }));

  const linePath = buildSmoothPath(points);
  const areaPath = `${linePath} L ${points[9].x.toFixed(1)} ${(SVG_H - PAD_Y).toFixed(1)} L ${points[0].x.toFixed(1)} ${(SVG_H - PAD_Y).toFixed(1)} Z`;

  const updateFromPointer = (idx: number, clientY: number) => {
    const svg = svgRef.current;
    if (!svg) return;
    const rect = svg.getBoundingClientRect();
    const scaledY = ((clientY - rect.top) / rect.height) * SVG_H;
    const nextGains = [...eq.gains_db];
    nextGains[idx] = yToGain(scaledY);
    onChange({
      ...eq,
      enabled: true,
      preset: "custom",
      gains_db: nextGains,
    });
  };

  const accent = eq.underwater ? "#38bdf8" : "#8cebd0";

  return (
    <div
      className="flex flex-col gap-5 rounded-3xl border p-6"
      style={{
        background:
          "linear-gradient(180deg, rgba(255,255,255,0.06) 0%, rgba(12,16,24,0.72) 100%)",
        borderColor: "rgba(255,255,255,0.12)",
      }}
    >
      {/* Header Row */}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 className="text-lg font-bold tracking-tight text-white">
            Spline Equalizer &amp; DSP
          </h2>
          <p className="text-xs text-zinc-400">
            Real-time 10-band stereo Biquad filter running inline inside Rust playback
          </p>
        </div>

        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={() =>
              onChange({
                ...eq,
                enabled: !eq.enabled,
              })
            }
            className="cursor-pointer rounded-full border px-3.5 py-1.5 text-xs font-semibold transition-all"
            style={{
              backgroundColor: eq.enabled
                ? "rgba(140,235,208,0.16)"
                : "rgba(255,255,255,0.05)",
              borderColor: eq.enabled
                ? "rgba(140,235,208,0.45)"
                : "rgba(255,255,255,0.12)",
              color: eq.enabled ? "#8cebd0" : "#9ca3af",
            }}
          >
            {eq.enabled ? "EQ On" : "EQ Bypassed"}
          </button>

          <button
            type="button"
            onClick={() =>
              onChange({
                ...eq,
                underwater: !eq.underwater,
                underwater_cutoff_hz: eq.underwater_cutoff_hz || 420,
              })
            }
            className="inline-flex cursor-pointer items-center gap-1.5 rounded-full border px-3.5 py-1.5 text-xs font-semibold transition-all"
            style={{
              backgroundColor: eq.underwater
                ? "rgba(56,189,248,0.22)"
                : "rgba(255,255,255,0.05)",
              borderColor: eq.underwater
                ? "rgba(56,189,248,0.6)"
                : "rgba(255,255,255,0.12)",
              color: eq.underwater ? "#7dd3fc" : "#d4d4d8",
              boxShadow: eq.underwater
                ? "0 0 18px rgba(56,189,248,0.25)"
                : undefined,
            }}
          >
            <Waves className="h-3.5 w-3.5" />
            Underwater Effect
          </button>

          <button
            type="button"
            aria-label="Reset EQ"
            onClick={() =>
              onChange({
                enabled: true,
                underwater: false,
                underwater_cutoff_hz: 420,
                preset: "flat",
                gains_db: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
              })
            }
            className="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-full border text-zinc-400 hover:bg-white/10 hover:text-white"
            style={{ borderColor: "rgba(255,255,255,0.12)" }}
          >
            <RotateCcw className="h-3.5 w-3.5" />
          </button>
        </div>
      </div>

      {/* Presets */}
      <div className="flex flex-wrap gap-2">
        {PRESETS.map((p) => {
          const active = eq.preset === p.id;
          return (
            <button
              key={p.id}
              type="button"
              onClick={() =>
                onChange({
                  enabled: true,
                  underwater: p.underwater,
                  underwater_cutoff_hz: p.cutoff ?? eq.underwater_cutoff_hz,
                  preset: p.id,
                  gains_db: [...p.gains],
                })
              }
              className="cursor-pointer rounded-full border px-3 py-1 text-xs font-medium transition-all"
              style={{
                backgroundColor: active
                  ? "rgba(255,255,255,0.14)"
                  : "rgba(255,255,255,0.04)",
                borderColor: active
                  ? accent
                  : "rgba(255,255,255,0.1)",
                color: active ? "#ffffff" : "#a1a1aa",
              }}
            >
              {p.label}
            </button>
          );
        })}
      </div>

      {/* Interactive Spline Graph */}
      <div
        className="relative overflow-hidden rounded-2xl border p-2"
        style={{
          backgroundColor: "rgba(5,7,12,0.62)",
          borderColor: "rgba(255,255,255,0.09)",
        }}
      >
        <svg
          ref={svgRef}
          viewBox={`0 0 ${SVG_W} ${SVG_H}`}
          className="h-56 w-full select-none touch-none"
          onPointerMove={(e) => {
            if (dragIdx !== null) {
              updateFromPointer(dragIdx, e.clientY);
            }
          }}
          onPointerUp={() => setDragIdx(null)}
          onPointerLeave={() => setDragIdx(null)}
        >
          <defs>
            <linearGradient id="sfEqFill" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0%" stopColor={accent} stopOpacity="0.34" />
              <stop offset="100%" stopColor={accent} stopOpacity="0.02" />
            </linearGradient>
          </defs>

          {/* Horizontal dB grid lines */}
          {[-12, -6, 0, 6, 12].map((db) => {
            const y = gainToY(db);
            return (
              <g key={db}>
                <line
                  x1={PAD_X}
                  x2={SVG_W - PAD_X}
                  y1={y}
                  y2={y}
                  stroke={db === 0 ? "rgba(255,255,255,0.22)" : "rgba(255,255,255,0.07)"}
                  strokeDasharray={db === 0 ? undefined : "4 4"}
                  strokeWidth="1"
                />
                <text
                  x={PAD_X - 8}
                  y={y + 3}
                  textAnchor="end"
                  fontSize="9"
                  fill="rgba(255,255,255,0.45)"
                  fontFamily="ui-monospace, Consolas, monospace"
                >
                  {db > 0 ? `+${db}` : db}
                </text>
              </g>
            );
          })}

          {/* Filled curve */}
          <path d={areaPath} fill="url(#sfEqFill)" />
          <path
            d={linePath}
            fill="none"
            stroke={accent}
            strokeWidth="2.8"
            strokeLinecap="round"
            opacity={eq.enabled ? 1 : 0.35}
          />

          {/* Zero baseline marker */}
          <line
            x1={PAD_X}
            x2={SVG_W - PAD_X}
            y1={midY}
            y2={midY}
            stroke="transparent"
          />

          {/* Draggable Nodes + Frequency labels */}
          {points.map((pt, i) => {
            const isDragging = dragIdx === i;
            return (
              <g key={EQ_BAND_LABELS[i]}>
                <text
                  x={pt.x}
                  y={SVG_H - 6}
                  textAnchor="middle"
                  fontSize="10"
                  fill="rgba(255,255,255,0.58)"
                  fontFamily="ui-monospace, Consolas, monospace"
                >
                  {EQ_BAND_LABELS[i]}
                </text>
                {isDragging && (
                  <text
                    x={pt.x}
                    y={Math.max(14, pt.y - 14)}
                    textAnchor="middle"
                    fontSize="10"
                    fontWeight="700"
                    fill="#ffffff"
                    fontFamily="ui-monospace, Consolas, monospace"
                  >
                    {pt.db > 0 ? `+${pt.db.toFixed(1)}` : pt.db.toFixed(1)} dB
                  </text>
                )}
                <circle
                  cx={pt.x}
                  cy={pt.y}
                  r={isDragging ? 11 : 7}
                  fill={accent}
                  opacity={isDragging ? 0.3 : 0.16}
                />
                <circle
                  cx={pt.x}
                  cy={pt.y}
                  r={isDragging ? 6 : 5}
                  fill="#0a0d14"
                  stroke={accent}
                  strokeWidth="2.4"
                  style={{ cursor: "ns-resize" }}
                  onPointerDown={(e) => {
                    e.currentTarget.setPointerCapture(e.pointerId);
                    setDragIdx(i);
                    updateFromPointer(i, e.clientY);
                  }}
                />
              </g>
            );
          })}
        </svg>
      </div>

      {/* Underwater Cutoff Slider */}
      <div
        className="flex flex-wrap items-center justify-between gap-4 rounded-2xl border px-4 py-3"
        style={{
          backgroundColor: eq.underwater
            ? "rgba(56,189,248,0.09)"
            : "rgba(255,255,255,0.03)",
          borderColor: eq.underwater
            ? "rgba(56,189,248,0.3)"
            : "rgba(255,255,255,0.08)",
        }}
      >
        <div>
          <div className="text-xs font-semibold text-white">
            Underwater Low-Pass Cutoff (24 dB/oct Butterworth)
          </div>
          <div className="text-[11px] text-zinc-400">
            Lower Hz sounds deeper underwater · Higher Hz opens back up smoothly
          </div>
        </div>
        <div className="flex items-center gap-3">
          <input
            type="range"
            min={180}
            max={1600}
            step={10}
            value={Math.round(eq.underwater_cutoff_hz)}
            onChange={(e) =>
              onChange({
                ...eq,
                underwater: true,
                underwater_cutoff_hz: Number(e.target.value),
              })
            }
            className="w-40 accent-sky-400 cursor-pointer"
          />
          <span className="w-16 text-right font-mono text-xs font-semibold text-sky-300 tabular-nums">
            {Math.round(eq.underwater_cutoff_hz)} Hz
          </span>
        </div>
      </div>
    </div>
  );
}
