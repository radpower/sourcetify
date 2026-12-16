import { motion } from "framer-motion";
import {
  Blocks,
  Gauge,
  LayoutDashboard,
  Palette,
  Settings,
  Sparkles,
} from "lucide-react";
import { SPRING_INSTANT, SPRING_SNAPPY } from "../motion/springs";
import type {
  SpotifyDetection,
  StudioTab,
  UpdateStatus,
} from "../lib/tauri";

export interface SidebarProps {
  activeTab: StudioTab;
  onSelectTab: (tab: StudioTab) => void;
  detection: SpotifyDetection | null;
  updateStatus: UpdateStatus;
  reducedMotion: boolean;
  hasPendingChanges: boolean;
}

interface NavItem {
  id: StudioTab;
  label: string;
  icon: typeof LayoutDashboard;
}

const NAV_ITEMS: readonly NavItem[] = [
  { id: "dashboard", label: "Dashboard", icon: LayoutDashboard },
  { id: "themes", label: "Themes", icon: Palette },
  { id: "customizer", label: "Customizer", icon: Sparkles },
  { id: "extensions", label: "Extensions", icon: Blocks },
  { id: "motion", label: "120Hz Motion", icon: Gauge },
  { id: "settings", label: "Updates & Settings", icon: Settings },
];

export function Sidebar({
  activeTab,
  onSelectTab,
  detection,
  updateStatus,
  reducedMotion,
  hasPendingChanges,
}: SidebarProps) {
  const hasUpdate =
    updateStatus.kind === "available" ||
    updateStatus.kind === "ready_to_install";

  const statusMeta = (() => {
    if (!detection) {
      return {
        label: "Scanning Spotify...",
        sub: "Checking install paths",
        dotColor: "var(--faint)",
      };
    }
    if (detection.status === "MicrosoftStoreUnsupported") {
      return {
        label: "MS Store Sandbox",
        sub: "Official installer needed",
        dotColor: "var(--warn)",
      };
    }
    if (detection.status === "NotFound") {
      return {
        label: "Spotify Not Found",
        sub: "Set path on Dashboard",
        dotColor: "var(--bad)",
      };
    }
    if (detection.patch_status === "Patched") {
      return {
        label: "Spotify Patched",
        sub: detection.version ? `v${detection.version}` : "Ready",
        dotColor: "var(--accent)",
      };
    }
    if (detection.patch_status === "NeedsRepatch") {
      return {
        label: "Needs Re-Patch",
        sub: detection.version
          ? `Updated v${detection.version}`
          : "Spotify updated",
        dotColor: "var(--warn)",
      };
    }
    return {
      label: "Stock Spotify",
      sub: detection.version ? `v${detection.version}` : "Ready to patch",
      dotColor: "var(--muted)",
    };
  })();

  return (
    <aside
      className="flex w-[232px] shrink-0 flex-col justify-between bg-panel p-3"
      style={{ borderRight: "1px solid var(--line)" }}
    >
      {/* Navigation */}
      <nav aria-label="Primary navigation" className="flex flex-col gap-1">
        <span className="px-2.5 pb-1.5 pt-1 text-[10px] font-semibold uppercase tracking-wider text-faint">
          Studio
        </span>

        {NAV_ITEMS.map((item) => {
          const Icon = item.icon;
          const isActive = activeTab === item.id;
          const showUpdateDot = item.id === "settings" && hasUpdate;
          const showPendingDot = item.id === "dashboard" && hasPendingChanges;

          return (
            <button
              key={item.id}
              type="button"
              onClick={() => onSelectTab(item.id)}
              className={`relative flex w-full cursor-pointer items-center gap-2.5 rounded-lg px-2.5 py-2 text-left text-[13px] font-medium transition-colors ${
                isActive ? "text-fg" : "text-muted hover:bg-hover hover:text-fg"
              }`}
            >
              {isActive && (
                <motion.div
                  layoutId="sidebar-active"
                  transition={reducedMotion ? SPRING_INSTANT : SPRING_SNAPPY}
                  className="absolute inset-0 rounded-lg"
                  style={{
                    backgroundColor: "var(--raised)",
                    border: "1px solid var(--line-strong)",
                  }}
                />
              )}

              <span className="relative z-10 flex w-full items-center gap-2.5">
                <Icon
                  className="h-4 w-4 shrink-0"
                  style={{
                    color: isActive ? "var(--accent)" : "currentColor",
                  }}
                />
                <span className="flex-1 truncate">{item.label}</span>
                {showUpdateDot && (
                  <span
                    className="h-2 w-2 shrink-0 rounded-full"
                    style={{ backgroundColor: "var(--accent)" }}
                    title="Update available"
                  />
                )}
                {showPendingDot && (
                  <span
                    className="h-2 w-2 shrink-0 rounded-full"
                    style={{ backgroundColor: "var(--warn)" }}
                    title="Unapplied changes"
                  />
                )}
              </span>
            </button>
          );
        })}
      </nav>

      {/* Bottom Live Spotify Status Badge */}
      <button
        type="button"
        onClick={() => onSelectTab("dashboard")}
        className="bento-card flex w-full cursor-pointer flex-col gap-1 p-3 text-left transition-colors hover:border-line-strong"
      >
        <div className="flex items-center justify-between gap-2">
          <span className="text-[10px] font-semibold uppercase tracking-wider text-faint">
            Target Client
          </span>
          <span
            className="h-2 w-2 rounded-full"
            style={{ backgroundColor: statusMeta.dotColor }}
          />
        </div>
        <span className="truncate text-[13px] font-medium text-fg">
          {statusMeta.label}
        </span>
        <span className="truncate font-mono text-[11px] text-muted">
          {statusMeta.sub}
        </span>
      </button>
    </aside>
  );
}
