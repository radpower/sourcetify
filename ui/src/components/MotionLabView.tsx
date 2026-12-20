import { useEffect, useMemo, useRef, useState } from "react";
import { motion } from "framer-motion";
import {
  Activity,
  Check,
  Cpu,
  Gauge,
  Play,
  RotateCcw,
  Sparkles,
  Zap,
} from "lucide-react";
import {
  BENTO_ITEM,
  BENTO_STAGGER,
  MOTION_PROFILES,
  SPRING_INSTANT,
  SPRING_MODAL,
  SPRING_SILKY,
  SPRING_SNAPPY,
  type MotionProfileId,
} from "../motion/springs";
import { FpsBadge } from "./FpsBadge";

export interface MotionLabViewProps {
  motionProfile: string;
  reducedMotion: boolean;
  fpsHud: boolean;
  onChangeMotionProfile: (profile: MotionProfileId) => void;
  onToggleReducedMotion: (enabled: boolean) => void;
  onToggleFpsHud: (enabled: boolean) => void;
  onApplyPatch?: () => void;
  isPatching?: boolean;
  canPatch?: boolean;
  hasPendingChanges?: boolean;
}

interface SpringToggleProps {
  checked: boolean;
  onToggle: () => void;
  reducedMotion: boolean;
  label: string;
}

function SpringToggle({
  checked,
  onToggle,
  reducedMotion,
  label,
}: SpringToggleProps) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      onClick={onToggle}
      className="relative inline-flex h-6 w-11 shrink-0 cursor-pointer items-center rounded-full p-0.5 transition-colors"
      style={{
        backgroundColor: checked ? "var(--accent)" : "var(--raised)",
        border: `1px solid ${checked ? "var(--accent)" : "var(--line-strong)"}`,
      }}
    >
      <motion.span
        className="block h-4.5 w-4.5 rounded-full"
        animate={{ x: checked ? 20 : 0 }}
        transition={reducedMotion ? SPRING_INSTANT : SPRING_SNAPPY}
        style={{
          backgroundColor: checked ? "var(--on-accent)" : "var(--fg)",
        }}
      />
    </button>
  );
}

const PLAYGROUND_PRESETS = [
  { label: "Snappy 120Hz", stiffness: 520, damping: 36, mass: 0.75 },
  { label: "Silky Spring", stiffness: 360, damping: 32, mass: 0.9 },
  { label: "Modal", stiffness: 460, damping: 34, mass: 0.85 },
  { label: "Bouncy", stiffness: 420, damping: 18, mass: 0.8 },
] as const;

export function MotionLabView({
  motionProfile,
  reducedMotion,
  fpsHud,
  onChangeMotionProfile,
  onToggleReducedMotion,
  onToggleFpsHud,
  onApplyPatch,
  isPatching = false,
  canPatch = true,
  hasPendingChanges = false,
}: MotionLabViewProps) {
  const [stiffness, setStiffness] = useState<number>(520);
  const [damping, setDamping] = useState<number>(36);
  const [mass, setMass] = useState<number>(0.75);
  const [puckAtEnd, setPuckAtEnd] = useState<boolean>(false);
  const [cascadeKey, setCascadeKey] = useState<number>(0);
  const [trackTravelPx, setTrackTravelPx] = useState<number>(340);
  const trackRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    const el = trackRef.current;
    if (!el) return;
    const updateWidth = () => {
      // 80px puck + 16px horizontal padding
      setTrackTravelPx(Math.max(120, el.clientWidth - 96));
    };
    updateWidth();
    const observer = new ResizeObserver(updateWidth);
    observer.observe(el);
    return () => observer.disconnect();
  }, []);

  const springPhysics = useMemo(() => {
    const omega0 = Math.sqrt(stiffness / mass);
    const zeta = damping / (2 * Math.sqrt(stiffness * mass));
    const settleMs =
      zeta >= 1
        ? Math.round((5.5 / (omega0 * (zeta - Math.sqrt(Math.max(0, zeta * zeta - 1)) || 1))) * 1000)
        : Math.round((4.6 / (zeta * omega0)) * 1000);
    const regime =
      Math.abs(zeta - 1) < 0.08
        ? "Critically Damped"
        : zeta < 1
          ? "Underdamped"
          : "Overdamped";
    return {
      zeta: zeta.toFixed(2),
      omega0: omega0.toFixed(1),
      settleMs: Math.min(999, Math.max(40, settleMs)),
      regime,
    };
  }, [stiffness, damping, mass]);

  const activeTransition = reducedMotion
    ? SPRING_INSTANT
    : {
        type: "spring" as const,
        stiffness,
        damping,
        mass,
      };

  const applyPreset = (preset: (typeof PLAYGROUND_PRESETS)[number]) => {
    setStiffness(preset.stiffness);
    setDamping(preset.damping);
    setMass(preset.mass);
    setPuckAtEnd((prev) => !prev);
  };

  return (
    <motion.div
      variants={BENTO_STAGGER}
      initial="initial"
      animate="animate"
      exit="exit"
      className="mx-auto flex w-full max-w-6xl flex-col gap-5 pb-10"
    >
      {/* Header */}
      <motion.div
        variants={BENTO_ITEM}
        className="flex flex-wrap items-center justify-between gap-4 rounded-2xl p-5"
        style={{
          backgroundColor: "var(--surface)",
          border: "1px solid var(--line)",
        }}
      >
        <div className="flex items-start gap-3.5">
          <div
            className="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl"
            style={{
              backgroundColor: "var(--accent-soft)",
              border: "1px solid var(--line-strong)",
              color: "var(--accent)",
            }}
          >
            <Gauge className="h-5 w-5" />
          </div>
          <div>
            <div className="flex items-center gap-2.5">
              <h1
                className="text-xl font-semibold tracking-tight"
                style={{
                  color: "var(--fg)",
                  fontFamily: "var(--font-brand)",
                }}
              >
                120Hz Motion &amp; Anti-Lag Lab
              </h1>
              <span
                className="rounded-full px-2 py-0.5 text-[11px] font-medium"
                style={{
                  backgroundColor: "var(--raised)",
                  border: "1px solid var(--line)",
                  color: "var(--accent)",
                  fontFamily: "var(--font-mono)",
                }}
              >
                8.33 ms budget
              </span>
            </div>
            <p className="mt-1 text-sm" style={{ color: "var(--muted)" }}>
              Tune injected Spotify CSS timing curves and test GPU-composited
              Framer Motion springs in real time.
            </p>
          </div>
        </div>

        <div className="flex items-center gap-3">
          <FpsBadge enabled={true} />
          {onApplyPatch && (
            <motion.button
              type="button"
              onClick={onApplyPatch}
              disabled={isPatching || !canPatch}
              whileHover={reducedMotion || !canPatch ? undefined : { scale: 1.02 }}
              whileTap={reducedMotion || !canPatch ? undefined : { scale: 0.98 }}
              transition={SPRING_SNAPPY}
              className="inline-flex cursor-pointer items-center gap-2 rounded-xl px-4 py-2 text-xs font-semibold transition-opacity disabled:cursor-not-allowed disabled:opacity-50"
              style={{
                backgroundColor: hasPendingChanges
                  ? "var(--accent)"
                  : "var(--raised)",
                color: hasPendingChanges ? "var(--on-accent)" : "var(--fg)",
                border: `1px solid ${hasPendingChanges ? "var(--accent)" : "var(--line-strong)"}`,
              }}
            >
              <Zap className="h-3.5 w-3.5" />
              {isPatching ? "Patching Spotify..." : "Apply to Spotify"}
            </motion.button>
          )}
        </div>
      </motion.div>

      {/* Spotify Injected CSS Motion Profiles */}
      <motion.section variants={BENTO_ITEM} className="flex flex-col gap-3">
        <div className="flex items-center justify-between px-1">
          <div>
            <h2
              className="text-sm font-semibold tracking-tight"
              style={{ color: "var(--fg)", fontFamily: "var(--font-brand)" }}
            >
              Spotify Injected Motion Profile
            </h2>
            <p className="text-xs" style={{ color: "var(--muted)" }}>
              Written into{" "}
              <code
                className="rounded px-1 py-0.5"
                style={{
                  backgroundColor: "var(--raised)",
                  fontFamily: "var(--font-mono)",
                }}
              >
                sourcetify/perf.css
              </code>{" "}
              inside Spotify&apos;s{" "}
              <code
                className="rounded px-1 py-0.5"
                style={{
                  backgroundColor: "var(--raised)",
                  fontFamily: "var(--font-mono)",
                }}
              >
                xpui.spa
              </code>
              .
            </p>
          </div>
          <span
            className="text-[11px]"
            style={{ color: "var(--faint)", fontFamily: "var(--font-mono)" }}
          >
            active: {motionProfile}
          </span>
        </div>

        <div className="grid grid-cols-1 gap-3.5 md:grid-cols-3">
          {MOTION_PROFILES.map((profile) => {
            const active = motionProfile === profile.id;
            return (
              <motion.button
                key={profile.id}
                type="button"
                onClick={() => onChangeMotionProfile(profile.id)}
                whileHover={reducedMotion ? undefined : { y: -2 }}
                whileTap={reducedMotion ? undefined : { scale: 0.99 }}
                transition={SPRING_SNAPPY}
                className="group flex cursor-pointer flex-col justify-between gap-4 rounded-2xl p-4 text-left transition-colors"
                style={{
                  backgroundColor: active ? "var(--raised)" : "var(--surface)",
                  border: `1px solid ${active ? "var(--accent)" : "var(--line)"}`,
                }}
              >
                <div className="flex flex-col gap-2">
                  <div className="flex items-center justify-between gap-2">
                    <span
                      className="text-sm font-semibold"
                      style={{
                        color: "var(--fg)",
                        fontFamily: "var(--font-brand)",
                      }}
                    >
                      {profile.name}
                    </span>
                    <span
                      className="inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-[10px] font-medium"
                      style={{
                        backgroundColor: active
                          ? "var(--accent-soft)"
                          : "var(--panel)",
                        color: active ? "var(--accent)" : "var(--muted)",
                        border: `1px solid ${active ? "var(--accent)" : "var(--line)"}`,
                        fontFamily: "var(--font-mono)",
                      }}
                    >
                      {active && <Check className="h-3 w-3" />}
                      {profile.durationLabel}
                    </span>
                  </div>
                  <p className="text-xs leading-relaxed" style={{ color: "var(--muted)" }}>
                    {profile.description}
                  </p>
                </div>

                <div
                  className="flex items-center justify-between rounded-xl px-3 py-2 text-[11px]"
                  style={{
                    backgroundColor: "var(--panel)",
                    border: "1px solid var(--line)",
                    color: "var(--faint)",
                    fontFamily: "var(--font-mono)",
                  }}
                >
                  <span className="truncate">{profile.easingLabel}</span>
                  <span style={{ color: active ? "var(--accent)" : "var(--muted)" }}>
                    {profile.badge}
                  </span>
                </div>
              </motion.button>
            );
          })}
        </div>
      </motion.section>

      {/* Bento Row: Interactive 120Hz Spring Playground + Studio Motion Preferences */}
      <div className="grid grid-cols-1 gap-4 lg:grid-cols-3">
        {/* Interactive 120Hz Spring Physics Playground */}
        <motion.section
          variants={BENTO_ITEM}
          className="flex flex-col gap-4 rounded-2xl p-5 lg:col-span-2"
          style={{
            backgroundColor: "var(--surface)",
            border: "1px solid var(--line)",
          }}
        >
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div className="flex items-center gap-2.5">
              <Sparkles className="h-4 w-4" style={{ color: "var(--accent)" }} />
              <h2
                className="text-sm font-semibold tracking-tight"
                style={{ color: "var(--fg)", fontFamily: "var(--font-brand)" }}
              >
                120Hz Spring Physics Playground
              </h2>
            </div>

            <div className="flex flex-wrap items-center gap-1.5">
              {PLAYGROUND_PRESETS.map((preset) => {
                const selected =
                  stiffness === preset.stiffness &&
                  damping === preset.damping &&
                  mass === preset.mass;
                return (
                  <button
                    key={preset.label}
                    type="button"
                    onClick={() => applyPreset(preset)}
                    className="cursor-pointer rounded-lg px-2.5 py-1 text-[11px] font-medium transition-colors"
                    style={{
                      backgroundColor: selected
                        ? "var(--accent-soft)"
                        : "var(--panel)",
                      border: `1px solid ${selected ? "var(--accent)" : "var(--line)"}`,
                      color: selected ? "var(--accent)" : "var(--muted)",
                    }}
                  >
                    {preset.label}
                  </button>
                );
              })}
            </div>
          </div>

          {/* Interactive Impulse Track */}
          <div
            className="flex flex-col gap-3 rounded-xl p-4"
            style={{
              backgroundColor: "var(--panel)",
              border: "1px solid var(--line)",
            }}
          >
            <div className="flex items-center justify-between gap-2">
              <span
                className="text-xs font-medium"
                style={{ color: "var(--muted)" }}
              >
                Compositor Impulse Track (GPU{" "}
                <code style={{ fontFamily: "var(--font-mono)" }}>
                  translateX
                </code>{" "}
                only)
              </span>
              <div className="flex items-center gap-2">
                <button
                  type="button"
                  onClick={() => setPuckAtEnd((prev) => !prev)}
                  className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-semibold"
                  style={{
                    backgroundColor: "var(--accent)",
                    color: "var(--on-accent)",
                  }}
                >
                  <Play className="h-3 w-3 fill-current" />
                  Fire Impulse
                </button>
                <button
                  type="button"
                  onClick={() => setCascadeKey((k) => k + 1)}
                  className="inline-flex cursor-pointer items-center gap-1.5 rounded-lg px-2.5 py-1.5 text-xs font-medium"
                  style={{
                    backgroundColor: "var(--raised)",
                    border: "1px solid var(--line)",
                    color: "var(--fg)",
                  }}
                >
                  <RotateCcw className="h-3 w-3" />
                  Stagger
                </button>
              </div>
            </div>

            <div
              ref={trackRef}
              onClick={() => setPuckAtEnd((prev) => !prev)}
              className="relative flex h-12 cursor-pointer items-center overflow-hidden rounded-xl px-2"
              style={{
                backgroundColor: "var(--surface)",
                border: "1px solid var(--line)",
              }}
              title="Click anywhere on track to fire spring impulse"
            >
              <div
                className="pointer-events-none absolute right-4 left-4 h-px"
                style={{ backgroundColor: "var(--line-strong)" }}
              />
              <motion.div
                className="relative z-10 flex h-8 w-20 items-center justify-center rounded-lg text-[11px] font-semibold select-none"
                animate={{ x: puckAtEnd ? trackTravelPx : 0 }}
                transition={activeTransition}
                style={{
                  backgroundColor: "var(--accent)",
                  color: "var(--on-accent)",
                  fontFamily: "var(--font-mono)",
                }}
              >
                120Hz
              </motion.div>
            </div>

            {/* Staggered Cascade Preview */}
            <motion.div
              key={cascadeKey}
              variants={BENTO_STAGGER}
              initial="initial"
              animate="animate"
              className="grid grid-cols-4 gap-2 pt-1"
            >
              {["T1 · 0ms", "T2 · 35ms", "T3 · 70ms", "T4 · 105ms"].map(
                (label) => (
                  <motion.div
                    key={label}
                    variants={{
                      initial: { opacity: 0, y: 8, scale: 0.97 },
                      animate: {
                        opacity: 1,
                        y: 0,
                        scale: 1,
                        transition: activeTransition,
                      },
                    }}
                    className="rounded-lg px-2.5 py-2 text-center text-[11px]"
                    style={{
                      backgroundColor: "var(--surface)",
                      border: "1px solid var(--line)",
                      color: "var(--muted)",
                      fontFamily: "var(--font-mono)",
                    }}
                  >
                    {label}
                  </motion.div>
                ),
              )}
            </motion.div>
          </div>

          {/* Sliders + Spring Telemetry */}
          <div className="grid grid-cols-1 gap-3 sm:grid-cols-3">
            <label
              className="flex flex-col gap-1.5 rounded-xl p-3"
              style={{
                backgroundColor: "var(--panel)",
                border: "1px solid var(--line)",
              }}
            >
              <div className="flex items-center justify-between text-xs">
                <span style={{ color: "var(--muted)" }}>Stiffness</span>
                <span
                  style={{
                    color: "var(--fg)",
                    fontFamily: "var(--font-mono)",
                    fontVariantNumeric: "tabular-nums",
                  }}
                >
                  {stiffness}
                </span>
              </div>
              <input
                type="range"
                min={150}
                max={700}
                step={10}
                value={stiffness}
                onChange={(e) => setStiffness(Number(e.target.value))}
                className="accent-[var(--accent)]"
              />
            </label>

            <label
              className="flex flex-col gap-1.5 rounded-xl p-3"
              style={{
                backgroundColor: "var(--panel)",
                border: "1px solid var(--line)",
              }}
            >
              <div className="flex items-center justify-between text-xs">
                <span style={{ color: "var(--muted)" }}>Damping</span>
                <span
                  style={{
                    color: "var(--fg)",
                    fontFamily: "var(--font-mono)",
                    fontVariantNumeric: "tabular-nums",
                  }}
                >
                  {damping}
                </span>
              </div>
              <input
                type="range"
                min={12}
                max={60}
                step={1}
                value={damping}
                onChange={(e) => setDamping(Number(e.target.value))}
                className="accent-[var(--accent)]"
              />
            </label>

            <label
              className="flex flex-col gap-1.5 rounded-xl p-3"
              style={{
                backgroundColor: "var(--panel)",
                border: "1px solid var(--line)",
              }}
            >
              <div className="flex items-center justify-between text-xs">
                <span style={{ color: "var(--muted)" }}>Mass</span>
                <span
                  style={{
                    color: "var(--fg)",
                    fontFamily: "var(--font-mono)",
                    fontVariantNumeric: "tabular-nums",
                  }}
                >
                  {mass.toFixed(2)}
                </span>
              </div>
              <input
                type="range"
                min={0.4}
                max={1.6}
                step={0.05}
                value={mass}
                onChange={(e) => setMass(Number(e.target.value))}
                className="accent-[var(--accent)]"
              />
            </label>
          </div>

          <div
            className="flex flex-wrap items-center justify-between gap-3 rounded-xl px-3.5 py-2.5 text-xs"
            style={{
              backgroundColor: "var(--panel)",
              border: "1px solid var(--line)",
              fontFamily: "var(--font-mono)",
              fontVariantNumeric: "tabular-nums",
            }}
          >
            <span style={{ color: "var(--muted)" }}>
              ζ = <strong style={{ color: "var(--fg)" }}>{springPhysics.zeta}</strong> ·{" "}
              ω₀ = <strong style={{ color: "var(--fg)" }}>{springPhysics.omega0} rad/s</strong>
            </span>
            <span style={{ color: "var(--accent)" }}>
              {springPhysics.regime} · ~{springPhysics.settleMs} ms settle
            </span>
          </div>
        </motion.section>

        {/* Studio Motion Preferences */}
        <motion.section
          variants={BENTO_ITEM}
          className="flex flex-col justify-between gap-4 rounded-2xl p-5"
          style={{
            backgroundColor: "var(--surface)",
            border: "1px solid var(--line)",
          }}
        >
          <div className="flex flex-col gap-4">
            <div className="flex items-center gap-2.5">
              <Activity className="h-4 w-4" style={{ color: "var(--accent)" }} />
              <h2
                className="text-sm font-semibold tracking-tight"
                style={{ color: "var(--fg)", fontFamily: "var(--font-brand)" }}
              >
                Telemetry &amp; Accessibility
              </h2>
            </div>

            <div
              className="flex items-center justify-between gap-3 rounded-xl p-3.5"
              style={{
                backgroundColor: "var(--panel)",
                border: "1px solid var(--line)",
              }}
            >
              <div>
                <div className="text-xs font-semibold" style={{ color: "var(--fg)" }}>
                  Titlebar FPS HUD
                </div>
                <div className="mt-0.5 text-[11px]" style={{ color: "var(--muted)" }}>
                  Live rolling <code style={{ fontFamily: "var(--font-mono)" }}>rAF</code>{" "}
                  FPS &amp; frame-time pill. 0% CPU when hidden.
                </div>
              </div>
              <SpringToggle
                checked={fpsHud}
                onToggle={() => onToggleFpsHud(!fpsHud)}
                reducedMotion={reducedMotion}
                label="Toggle Titlebar FPS HUD"
              />
            </div>

            <div
              className="flex items-center justify-between gap-3 rounded-xl p-3.5"
              style={{
                backgroundColor: "var(--panel)",
                border: "1px solid var(--line)",
              }}
            >
              <div>
                <div className="text-xs font-semibold" style={{ color: "var(--fg)" }}>
                  Reduced Motion
                </div>
                <div className="mt-0.5 text-[11px]" style={{ color: "var(--muted)" }}>
                  Snaps Studio springs &amp; disables Spotify CSS motion curves.
                </div>
              </div>
              <SpringToggle
                checked={reducedMotion}
                onToggle={() => onToggleReducedMotion(!reducedMotion)}
                reducedMotion={reducedMotion}
                label="Toggle Reduced Motion"
              />
            </div>
          </div>

          <div
            className="flex flex-col gap-2 rounded-xl p-3.5 text-[11px]"
            style={{
              backgroundColor: "var(--panel)",
              border: "1px solid var(--line)",
              color: "var(--muted)",
            }}
          >
            <div
              className="flex items-center gap-1.5 font-semibold"
              style={{ color: "var(--fg)" }}
            >
              <Cpu className="h-3.5 w-3.5" style={{ color: "var(--accent)" }} />
              Zero-Reflow Pipeline
            </div>
            <p className="leading-relaxed">
              Every spring in{" "}
              <code style={{ fontFamily: "var(--font-mono)" }}>
                springs.ts
              </code>{" "}
              animates strictly GPU-composited{" "}
              <code style={{ fontFamily: "var(--font-mono)" }}>transform</code>{" "}
              and{" "}
              <code style={{ fontFamily: "var(--font-mono)" }}>opacity</code>{" "}
              properties—preventing WebView2 layout thrash at 120–240Hz.
            </p>
            <div
              className="pt-1 text-[10px]"
              style={{ color: "var(--faint)", fontFamily: "var(--font-mono)" }}
            >
              SPRING_SILKY: {String((SPRING_SILKY as { stiffness?: number }).stiffness ?? 360)} /{" "}
              SPRING_MODAL: {String((SPRING_MODAL as { stiffness?: number }).stiffness ?? 460)}
            </div>
          </div>
        </motion.section>
      </div>
    </motion.div>
  );
}
