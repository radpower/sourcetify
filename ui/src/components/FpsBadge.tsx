import { useEffect, useState } from "react";

export interface FpsBadgeProps {
  enabled?: boolean;
  compact?: boolean;
  className?: string;
}

interface FrameStats {
  fps: number;
  frameMs: number;
}

const SAMPLE_WINDOW_MS = 350;
const MAX_SAMPLES = 45;

export function FpsBadge({
  enabled = true,
  compact = false,
  className = "",
}: FpsBadgeProps) {
  const [stats, setStats] = useState<FrameStats>({ fps: 120, frameMs: 8.3 });

  useEffect(() => {
    if (!enabled) {
      return;
    }

    let rafId = 0;
    let lastTime = performance.now();
    let lastReport = lastTime;
    const deltas: number[] = [];

    const tick = (now: number) => {
      const dt = now - lastTime;
      lastTime = now;

      if (dt > 0 && dt < 250) {
        deltas.push(dt);
        if (deltas.length > MAX_SAMPLES) {
          deltas.shift();
        }
      }

      if (now - lastReport >= SAMPLE_WINDOW_MS && deltas.length > 0) {
        let sum = 0;
        for (let i = 0; i < deltas.length; i += 1) {
          sum += deltas[i];
        }
        const avgMs = sum / deltas.length;
        const fps = Math.max(1, Math.round(1000 / avgMs));
        setStats({
          fps,
          frameMs: Number(avgMs.toFixed(1)),
        });
        lastReport = now;
      }

      rafId = window.requestAnimationFrame(tick);
    };

    rafId = window.requestAnimationFrame(tick);
    return () => {
      if (rafId !== 0) {
        window.cancelAnimationFrame(rafId);
      }
    };
  }, [enabled]);

  if (!enabled) {
    return null;
  }

  const dotColor =
    stats.fps >= 90
      ? "var(--accent)"
      : stats.fps >= 50
        ? "var(--warn)"
        : "var(--bad)";

  return (
    <div
      className={`inline-flex items-center gap-2 rounded-full px-2.5 py-1 text-[11px] font-medium select-none ${className}`}
      style={{
        backgroundColor: "var(--surface)",
        border: "1px solid var(--line)",
        color: "var(--fg)",
        fontFamily: "var(--font-mono)",
        fontVariantNumeric: "tabular-nums",
      }}
      title={`Rolling display refresh telemetry (${stats.fps} FPS / ${stats.frameMs.toFixed(1)} ms per frame)`}
    >
      <span
        className="h-1.5 w-1.5 rounded-full shrink-0"
        style={{
          backgroundColor: dotColor,
          boxShadow: `0 0 8px ${dotColor}`,
        }}
      />
      <span>{stats.fps} FPS</span>
      {!compact && (
        <>
          <span style={{ color: "var(--faint)" }}>·</span>
          <span style={{ color: "var(--muted)" }}>
            {stats.frameMs.toFixed(1)} ms
          </span>
        </>
      )}
    </div>
  );
}
