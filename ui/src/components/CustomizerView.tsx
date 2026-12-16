import { useState } from "react";
import { AnimatePresence, motion } from "framer-motion";
import {
  Check,
  Crown,
  Disc3,
  Image as ImageIcon,
  Layers,
  MousePointerClick,
  Sliders,
  Sparkles,
  User,
  X,
} from "lucide-react";
import type { CatalogSnapshot, PatcherConfig } from "../lib/tauri";
import {
  BENTO_ITEM,
  BENTO_STAGGER,
  SPRING_INSTANT,
  SPRING_MODAL,
  SPRING_SNAPPY,
} from "../motion/springs";
import {
  getProfileBannerVisual,
  sanitizeBannerUrl,
} from "../themes/presets";
import { LiveSpotifyPreview } from "./LiveSpotifyPreview";

export interface CustomizerViewProps {
  config: PatcherConfig;
  catalog: CatalogSnapshot;
  isPatching: boolean;
  hasPendingChanges: boolean;
  onUpdateConfig: (patch: Partial<PatcherConfig>) => void;
  onApplyPatch: () => void;
}

function renderButtonMiniDemo(styleId: string) {
  const baseClass =
    "inline-flex items-center gap-1 px-2.5 py-1 text-[10px] font-semibold";
  switch (styleId) {
    case "pill-glow":
      return (
        <span
          className={`${baseClass} rounded-full`}
          style={{
            backgroundColor: "var(--accent)",
            color: "var(--on-accent)",
            boxShadow: "0 0 12px var(--accent-soft), 0 0 4px var(--accent)",
          }}
        >
          Play
        </span>
      );
    case "squircle-sharp":
      return (
        <span
          className={`${baseClass} rounded-md`}
          style={{
            backgroundColor: "var(--accent)",
            color: "var(--on-accent)",
          }}
        >
          Play
        </span>
      );
    case "outline-editorial":
      return (
        <span
          className={`${baseClass} rounded-md`}
          style={{
            backgroundColor: "transparent",
            color: "var(--accent)",
            border: "1.5px solid var(--accent)",
          }}
        >
          Play
        </span>
      );
    case "tactile-3d":
      return (
        <span
          className={`${baseClass} rounded-lg`}
          style={{
            backgroundColor: "var(--accent)",
            color: "var(--on-accent)",
            boxShadow: "0 2px 0 rgba(0, 0, 0, 0.45)",
          }}
        >
          Play
        </span>
      );
    case "stock":
    default:
      return (
        <span
          className={`${baseClass} rounded-full`}
          style={{
            backgroundColor: "var(--raised)",
            color: "var(--fg)",
            border: "1px solid var(--line-strong)",
          }}
        >
          Play
        </span>
      );
  }
}

function renderPfpFrameDemo(frameId: string, reducedMotion: boolean) {
  const ringStyle = (() => {
    switch (frameId) {
      case "emerald-ring":
        return {
          background:
            "conic-gradient(from 0deg, var(--accent), rgba(127,227,196,0.35), var(--accent))",
        };
      case "neon-rotate":
        return {
          background:
            "conic-gradient(from 0deg, var(--accent), #60a5fa, #c084fc, var(--accent))",
          animation: reducedMotion
            ? undefined
            : "sourcetify-ring-rotate 3.2s linear infinite",
        };
      case "gold-crown":
        return {
          background:
            "conic-gradient(from 0deg, #f59e0b, #fde68a, #d97706, #f59e0b)",
        };
      case "holo-prism":
        return {
          background:
            "conic-gradient(from 45deg, #22d3ee, #a78bfa, #f472b6, #34d399, #22d3ee)",
          animation: reducedMotion
            ? undefined
            : "sourcetify-ring-rotate 4.5s linear infinite",
        };
      case "pixel-badge":
        return {
          backgroundColor: "var(--accent)",
          borderRadius: "8px",
        };
      case "none":
      default:
        return {
          backgroundColor: "var(--line-strong)",
        };
    }
  })();

  const isPixel = frameId === "pixel-badge";

  return (
    <div className="relative flex h-10 w-10 shrink-0 items-center justify-center">
      <div
        className={`absolute inset-0 ${isPixel ? "rounded-lg" : "rounded-full"}`}
        style={ringStyle}
      />
      <div
        className={`relative flex h-8 w-8 items-center justify-center ${
          isPixel ? "rounded-md" : "rounded-full"
        }`}
        style={{
          backgroundColor: "var(--panel)",
          border: "1px solid var(--line)",
        }}
      >
        <User className="h-3.5 w-3.5 text-fg" />
      </div>
      {frameId === "gold-crown" && (
        <Crown
          className="absolute -top-1.5 -right-1 h-3.5 w-3.5"
          style={{ color: "#fbbf24" }}
        />
      )}
    </div>
  );
}

export function CustomizerView({
  config,
  catalog,
  isPatching,
  hasPendingChanges,
  onUpdateConfig,
  onApplyPatch,
}: CustomizerViewProps) {
  const reducedMotion = config.reduced_motion;
  const springTransition = reducedMotion ? SPRING_INSTANT : SPRING_SNAPPY;

  const [bannerUrlDraft, setBannerUrlDraft] = useState(
    config.profile_banner_url ?? "",
  );

  const sanitizedDraft =
    bannerUrlDraft.trim().length > 0
      ? sanitizeBannerUrl(bannerUrlDraft)
      : null;
  const draftInvalid =
    bannerUrlDraft.trim().length > 0 && sanitizedDraft === null;

  const activePlayBar = catalog.player_bar_styles.find(
    (s) => s.id === config.player_bar_style,
  );
  const activeButton = catalog.button_styles.find(
    (s) => s.id === config.button_style,
  );
  const activeBanner = catalog.profile_banners.find(
    (s) => s.id === config.profile_banner_preset,
  );
  const activePfp = catalog.pfp_frames.find(
    (s) => s.id === config.pfp_frame_style,
  );

  const handleApplyBannerUrl = () => {
    const trimmed = bannerUrlDraft.trim();
    if (!trimmed) {
      onUpdateConfig({ profile_banner_url: null });
      return;
    }
    const clean = sanitizeBannerUrl(trimmed);
    if (clean) {
      onUpdateConfig({ profile_banner_url: clean });
    }
  };

  return (
    <div className="relative mx-auto flex w-full max-w-6xl flex-col gap-5 pb-24">
      {/* Studio Header Card */}
      <div className="bento-card flex flex-col gap-3 p-5">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex flex-col gap-1">
            <div className="flex items-center gap-2.5">
              <Sparkles className="h-4.5 w-4.5" style={{ color: "var(--accent)" }} />
              <h1 className="font-brand text-xl font-semibold tracking-tight text-fg">
                Visual Customizer Studio
              </h1>
              <span
                className="rounded-full px-2.5 py-0.5 font-mono text-[10px] font-medium"
                style={{
                  color: "var(--accent)",
                  backgroundColor: "var(--accent-soft)",
                }}
              >
                v0.3.0 Live Preview
              </span>
            </div>
            <p className="text-xs text-muted">
              Customize Spotify&apos;s animated player bar, button shapes,
              profile banner, and PFP avatar frame with instant GPU preview.
            </p>
          </div>

          <div className="flex flex-wrap items-center gap-2 font-mono text-[11px]">
            <span
              className="rounded-lg px-2.5 py-1 text-muted"
              style={{
                backgroundColor: "var(--panel)",
                border: "1px solid var(--line)",
              }}
            >
              Bar: <strong className="text-fg">{activePlayBar?.name ?? config.player_bar_style}</strong>
            </span>
            <span
              className="rounded-lg px-2.5 py-1 text-muted"
              style={{
                backgroundColor: "var(--panel)",
                border: "1px solid var(--line)",
              }}
            >
              Buttons: <strong className="text-fg">{activeButton?.name ?? config.button_style}</strong>
            </span>
            <span
              className="rounded-lg px-2.5 py-1 text-muted"
              style={{
                backgroundColor: "var(--panel)",
                border: "1px solid var(--line)",
              }}
            >
              Frame: <strong className="text-fg">{activePfp?.name ?? config.pfp_frame_style}</strong>
            </span>
          </div>
        </div>
      </div>

      {/* Main Split: 4 Customizer Sections + Sticky LiveSpotifyPreview */}
      <div className="grid grid-cols-1 gap-5 lg:grid-cols-12">
        <motion.div
          variants={reducedMotion ? undefined : BENTO_STAGGER}
          initial={reducedMotion ? false : "initial"}
          animate="animate"
          className="flex flex-col gap-5 lg:col-span-7"
        >
          {/* 1. Animated Play Bar */}
          <motion.section
            variants={reducedMotion ? undefined : BENTO_ITEM}
            className="bento-card flex flex-col gap-3.5 p-5"
          >
            <div className="flex items-center justify-between gap-2">
              <div className="flex items-center gap-2">
                <Disc3 className="h-4 w-4" style={{ color: "var(--accent)" }} />
                <h2 className="font-brand text-sm font-semibold text-fg">
                  Animated Play Bar
                </h2>
              </div>
              <span className="font-mono text-[11px] text-faint">
                {catalog.player_bar_styles.length} presets
              </span>
            </div>

            <div className="grid grid-cols-1 gap-2.5 sm:grid-cols-2">
              {catalog.player_bar_styles.map((styleMeta) => {
                const selected = config.player_bar_style === styleMeta.id;
                return (
                  <motion.button
                    key={styleMeta.id}
                    type="button"
                    whileTap={reducedMotion ? undefined : { scale: 0.985 }}
                    transition={springTransition}
                    onClick={() =>
                      onUpdateConfig({ player_bar_style: styleMeta.id })
                    }
                    className="flex cursor-pointer flex-col justify-between gap-2 rounded-xl p-3.5 text-left transition-colors"
                    style={{
                      backgroundColor: selected
                        ? "var(--accent-soft)"
                        : "var(--panel)",
                      border: `1px solid ${
                        selected ? "var(--accent)" : "var(--line)"
                      }`,
                    }}
                  >
                    <div className="flex w-full items-center justify-between gap-2">
                      <span className="font-brand text-xs font-semibold text-fg">
                        {styleMeta.name}
                      </span>
                      <div className="flex items-center gap-1.5">
                        <span
                          className="rounded px-1.5 py-0.5 font-mono text-[10px]"
                          style={{
                            color: selected ? "var(--accent)" : "var(--muted)",
                            backgroundColor: "var(--raised)",
                          }}
                        >
                          {styleMeta.badge}
                        </span>
                        {selected && (
                          <Check
                            className="h-3.5 w-3.5"
                            style={{ color: "var(--accent)" }}
                          />
                        )}
                      </div>
                    </div>
                    <p className="text-[11px] leading-relaxed text-muted">
                      {styleMeta.description}
                    </p>
                  </motion.button>
                );
              })}
            </div>
          </motion.section>

          {/* 2. Buttons & Controls */}
          <motion.section
            variants={reducedMotion ? undefined : BENTO_ITEM}
            className="bento-card flex flex-col gap-3.5 p-5"
          >
            <div className="flex items-center justify-between gap-2">
              <div className="flex items-center gap-2">
                <MousePointerClick
                  className="h-4 w-4"
                  style={{ color: "var(--accent)" }}
                />
                <h2 className="font-brand text-sm font-semibold text-fg">
                  Buttons & Controls
                </h2>
              </div>
              <span className="font-mono text-[11px] text-faint">
                {catalog.button_styles.length} styles
              </span>
            </div>

            <div className="grid grid-cols-1 gap-2.5 sm:grid-cols-2">
              {catalog.button_styles.map((btnMeta) => {
                const selected = config.button_style === btnMeta.id;
                return (
                  <motion.button
                    key={btnMeta.id}
                    type="button"
                    whileTap={reducedMotion ? undefined : { scale: 0.985 }}
                    transition={springTransition}
                    onClick={() =>
                      onUpdateConfig({ button_style: btnMeta.id })
                    }
                    className="flex cursor-pointer items-center justify-between gap-3 rounded-xl p-3.5 text-left transition-colors"
                    style={{
                      backgroundColor: selected
                        ? "var(--accent-soft)"
                        : "var(--panel)",
                      border: `1px solid ${
                        selected ? "var(--accent)" : "var(--line)"
                      }`,
                    }}
                  >
                    <div className="flex flex-col gap-1">
                      <div className="flex items-center gap-1.5">
                        <span className="font-brand text-xs font-semibold text-fg">
                          {btnMeta.name}
                        </span>
                        {selected && (
                          <Check
                            className="h-3.5 w-3.5"
                            style={{ color: "var(--accent)" }}
                          />
                        )}
                      </div>
                      <p className="text-[11px] leading-snug text-muted">
                        {btnMeta.description}
                      </p>
                    </div>
                    {renderButtonMiniDemo(btnMeta.id)}
                  </motion.button>
                );
              })}
            </div>
          </motion.section>

          {/* 3. Profile Banner */}
          <motion.section
            variants={reducedMotion ? undefined : BENTO_ITEM}
            className="bento-card flex flex-col gap-3.5 p-5"
          >
            <div className="flex items-center justify-between gap-2">
              <div className="flex items-center gap-2">
                <ImageIcon
                  className="h-4 w-4"
                  style={{ color: "var(--accent)" }}
                />
                <h2 className="font-brand text-sm font-semibold text-fg">
                  Profile Banner
                </h2>
              </div>
              <span className="font-mono text-[11px] text-faint">
                {activeBanner?.name ?? config.profile_banner_preset}
              </span>
            </div>

            <div className="grid grid-cols-2 gap-2.5 sm:grid-cols-3">
              {catalog.profile_banners.map((bannerMeta) => {
                const selected =
                  config.profile_banner_preset === bannerMeta.id &&
                  !config.profile_banner_url;
                const visual = getProfileBannerVisual(bannerMeta.id);

                return (
                  <motion.button
                    key={bannerMeta.id}
                    type="button"
                    whileTap={reducedMotion ? undefined : { scale: 0.985 }}
                    transition={springTransition}
                    onClick={() =>
                      onUpdateConfig({
                        profile_banner_preset: bannerMeta.id,
                        profile_banner_url: null,
                      })
                    }
                    className="flex cursor-pointer flex-col gap-2 rounded-xl p-2.5 text-left transition-colors"
                    style={{
                      backgroundColor: selected
                        ? "var(--accent-soft)"
                        : "var(--panel)",
                      border: `1px solid ${
                        selected ? "var(--accent)" : "var(--line)"
                      }`,
                    }}
                  >
                    <div
                      className="h-10 w-full rounded-lg"
                      style={{
                        backgroundColor: "var(--raised)",
                        backgroundImage:
                          visual.id === "none"
                            ? undefined
                            : visual.backgroundImage,
                        backgroundSize:
                          visual.id === "cyber-grid"
                            ? "14px 14px, 14px 14px, 100% 100%"
                            : "cover",
                        border: "1px solid var(--line)",
                      }}
                    />
                    <div className="flex items-center justify-between gap-1">
                      <span className="truncate font-brand text-[11px] font-semibold text-fg">
                        {bannerMeta.name}
                      </span>
                      {selected && (
                        <Check
                          className="h-3 w-3 shrink-0"
                          style={{ color: "var(--accent)" }}
                        />
                      )}
                    </div>
                  </motion.button>
                );
              })}
            </div>

            {/* Custom https:// Image URL input */}
            <div
              className="flex flex-col gap-2 rounded-xl p-3"
              style={{
                backgroundColor: "var(--panel)",
                border: "1px solid var(--line)",
              }}
            >
              <div className="flex items-center justify-between">
                <label
                  htmlFor="custom-banner-url-input"
                  className="text-[11px] font-medium text-muted"
                >
                  Custom Banner Image URL (strict{" "}
                  <code className="font-mono text-fg">https://</code>)
                </label>
                {config.profile_banner_url && (
                  <span
                    className="font-mono text-[10px]"
                    style={{ color: "var(--accent)" }}
                  >
                    Custom URL active
                  </span>
                )}
              </div>

              <div className="flex flex-col gap-2 sm:flex-row sm:items-center">
                <input
                  id="custom-banner-url-input"
                  type="url"
                  value={bannerUrlDraft}
                  onChange={(e) => setBannerUrlDraft(e.target.value)}
                  placeholder="https://images.unsplash.com/..."
                  className="w-full rounded-lg px-3 py-1.5 font-mono text-xs text-fg placeholder:text-faint"
                  style={{
                    backgroundColor: "var(--surface)",
                    border: `1px solid ${
                      draftInvalid ? "var(--bad)" : "var(--line-strong)"
                    }`,
                  }}
                />
                <div className="flex shrink-0 items-center gap-1.5">
                  <button
                    type="button"
                    disabled={draftInvalid}
                    onClick={handleApplyBannerUrl}
                    className="cursor-pointer rounded-lg px-3 py-1.5 text-xs font-semibold disabled:cursor-not-allowed disabled:opacity-45"
                    style={{
                      backgroundColor: "var(--accent)",
                      color: "var(--on-accent)",
                    }}
                  >
                    Set URL
                  </button>
                  {(bannerUrlDraft.length > 0 || config.profile_banner_url) && (
                    <button
                      type="button"
                      onClick={() => {
                        setBannerUrlDraft("");
                        onUpdateConfig({ profile_banner_url: null });
                      }}
                      aria-label="Clear custom banner URL"
                      className="inline-flex cursor-pointer items-center gap-1 rounded-lg px-2.5 py-1.5 text-xs text-muted hover:text-fg"
                      style={{
                        backgroundColor: "var(--raised)",
                        border: "1px solid var(--line)",
                      }}
                    >
                      <X className="h-3.5 w-3.5" />
                      Clear
                    </button>
                  )}
                </div>
              </div>

              {draftInvalid && (
                <span className="text-[11px]" style={{ color: "var(--bad)" }}>
                  Must start with https:// and contain no quotes, spaces, or
                  CSS-breaking characters.
                </span>
              )}
            </div>
          </motion.section>

          {/* 4. PFP Avatar Frame */}
          <motion.section
            variants={reducedMotion ? undefined : BENTO_ITEM}
            className="bento-card flex flex-col gap-3.5 p-5"
          >
            <div className="flex items-center justify-between gap-2">
              <div className="flex items-center gap-2">
                <Layers
                  className="h-4 w-4"
                  style={{ color: "var(--accent)" }}
                />
                <h2 className="font-brand text-sm font-semibold text-fg">
                  PFP Avatar Frame
                </h2>
              </div>
              <span className="font-mono text-[11px] text-faint">
                {catalog.pfp_frames.length} frames
              </span>
            </div>

            <div className="grid grid-cols-1 gap-2.5 sm:grid-cols-2">
              {catalog.pfp_frames.map((frameMeta) => {
                const selected = config.pfp_frame_style === frameMeta.id;
                return (
                  <motion.button
                    key={frameMeta.id}
                    type="button"
                    whileTap={reducedMotion ? undefined : { scale: 0.985 }}
                    transition={springTransition}
                    onClick={() =>
                      onUpdateConfig({ pfp_frame_style: frameMeta.id })
                    }
                    className="flex cursor-pointer items-center gap-3 rounded-xl p-3 text-left transition-colors"
                    style={{
                      backgroundColor: selected
                        ? "var(--accent-soft)"
                        : "var(--panel)",
                      border: `1px solid ${
                        selected ? "var(--accent)" : "var(--line)"
                      }`,
                    }}
                  >
                    {renderPfpFrameDemo(frameMeta.id, reducedMotion)}
                    <div className="flex min-w-0 flex-1 flex-col gap-0.5">
                      <div className="flex items-center justify-between gap-1">
                        <span className="truncate font-brand text-xs font-semibold text-fg">
                          {frameMeta.name}
                        </span>
                        {selected && (
                          <Check
                            className="h-3.5 w-3.5 shrink-0"
                            style={{ color: "var(--accent)" }}
                          />
                        )}
                      </div>
                      <p className="line-clamp-2 text-[11px] leading-snug text-muted">
                        {frameMeta.description}
                      </p>
                    </div>
                  </motion.button>
                );
              })}
            </div>
          </motion.section>
        </motion.div>

        {/* Pinned Sticky Live Spotify Preview */}
        <aside className="lg:col-span-5">
          <div className="flex flex-col gap-3 lg:sticky lg:top-4">
            <div className="bento-card flex items-center justify-between px-4 py-2.5">
              <div className="flex items-center gap-2 text-xs font-medium text-fg">
                <Sliders
                  className="h-3.5 w-3.5"
                  style={{ color: "var(--accent)" }}
                />
                Live Spotify Preview
              </div>
              <span className="font-mono text-[10px] text-faint">
                120Hz GPU Preview
              </span>
            </div>

            <LiveSpotifyPreview
              themeId={config.theme_id}
              enabledExtensions={config.enabled_extensions}
              playerBarStyle={config.player_bar_style}
              buttonStyle={config.button_style}
              profileBannerPreset={config.profile_banner_preset}
              profileBannerUrl={config.profile_banner_url}
              pfpFrameStyle={config.pfp_frame_style}
              customCss={config.custom_css}
              reducedMotion={config.reduced_motion}
            />
          </div>
        </aside>
      </div>

      {/* Sticky Bottom Apply CTA when dirty */}
      <AnimatePresence>
        {hasPendingChanges && (
          <motion.div
            initial={reducedMotion ? false : { opacity: 0, y: 18 }}
            animate={{ opacity: 1, y: 0 }}
            exit={reducedMotion ? undefined : { opacity: 0, y: 14 }}
            transition={reducedMotion ? SPRING_INSTANT : SPRING_MODAL}
            className="sticky bottom-3 z-20 flex flex-wrap items-center justify-between gap-3 rounded-2xl px-5 py-3.5"
            style={{
              backgroundColor: "var(--panel)",
              border:
                "1px solid color-mix(in srgb, var(--accent) 45%, var(--line-strong))",
              boxShadow: "0 12px 32px rgba(0, 0, 0, 0.45)",
            }}
          >
            <div className="flex items-center gap-2.5">
              <span
                className="h-2 w-2 rounded-full"
                style={{ backgroundColor: "var(--accent)" }}
              />
              <span className="text-xs font-medium text-fg">
                Visual Studio tweaks staged — inject into Spotify&apos;s{" "}
                <code className="font-mono text-fg">xpui.spa</code>.
              </span>
            </div>

            <motion.button
              type="button"
              whileTap={reducedMotion ? undefined : { scale: 0.98 }}
              transition={springTransition}
              disabled={isPatching}
              onClick={onApplyPatch}
              className="inline-flex cursor-pointer items-center gap-2 rounded-xl px-4 py-2 text-xs font-semibold disabled:cursor-not-allowed disabled:opacity-50"
              style={{
                backgroundColor: "var(--accent)",
                color: "var(--on-accent)",
              }}
            >
              <Sparkles className="h-3.5 w-3.5" />
              {isPatching
                ? "Applying Visual Studio..."
                : "Apply Visual Studio to Spotify"}
            </motion.button>
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  );
}
