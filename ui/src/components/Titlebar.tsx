import { useEffect, useState } from "react";
import { Copy, Download, Minus, Square, X } from "lucide-react";
import { BrandLogo } from "./BrandLogo";
import { FpsBadge } from "./FpsBadge";
import {
  windowClose,
  windowIsMaximized,
  windowMinimize,
  windowToggleMaximize,
  type UpdateStatus,
} from "../lib/tauri";

export interface TitlebarProps {
  appVersion: string;
  updateStatus: UpdateStatus;
  fpsHud: boolean;
  onOpenUpdates: () => void;
  onNavigateHome: () => void;
}

export function Titlebar({
  appVersion,
  updateStatus,
  fpsHud,
  onOpenUpdates,
  onNavigateHome,
}: TitlebarProps) {
  const [maximized, setMaximized] = useState(false);

  useEffect(() => {
    let active = true;
    void windowIsMaximized()
      .then((val) => {
        if (active) setMaximized(val);
      })
      .catch(() => {});

    const onResize = () => {
      void windowIsMaximized()
        .then((val) => {
          if (active) setMaximized(val);
        })
        .catch(() => {});
    };

    window.addEventListener("resize", onResize);
    return () => {
      active = false;
      window.removeEventListener("resize", onResize);
    };
  }, []);

  const updateBadge = (() => {
    if (updateStatus.kind === "available") {
      const ver = updateStatus.data.version.replace(/^v/i, "");
      return `Update v${ver}`;
    }
    if (updateStatus.kind === "ready_to_install") {
      const ver = updateStatus.data.info.version.replace(/^v/i, "");
      return `Restart v${ver}`;
    }
    return null;
  })();

  const handleToggleMaximize = async () => {
    const next = await windowToggleMaximize();
    setMaximized(next);
  };

  return (
    <header
      className="flex h-[42px] shrink-0 select-none items-center justify-between bg-canvas pl-3.5"
      style={{ borderBottom: "1px solid var(--line)" }}
    >
      {/* Left: Brand + Version + Drag Strip */}
      <div className="flex min-w-0 flex-1 items-center gap-2.5">
        <button
          type="button"
          onClick={onNavigateHome}
          className="inline-flex cursor-pointer items-center gap-2 rounded-md px-1.5 py-1 transition-colors hover:bg-hover"
          title="Sourcetify Dashboard"
        >
          <BrandLogo size={20} showWordmark />
        </button>

        <span
          className="rounded px-1.5 py-0.5 font-mono text-[11px] text-muted tabular-nums"
          style={{
            backgroundColor: "var(--surface)",
            border: "1px solid var(--line)",
          }}
        >
          v{appVersion}
        </span>

        {/* Draggable middle fill */}
        <div
          data-tauri-drag-region
          onDoubleClick={() => void handleToggleMaximize()}
          className="h-[42px] flex-1"
        />
      </div>

      {/* Right: Status Pills + Windows 11 Caption Controls */}
      <div className="flex items-center">
        <div className="flex items-center gap-2 pr-2">
          {updateBadge && (
            <button
              type="button"
              onClick={onOpenUpdates}
              className="inline-flex cursor-pointer items-center gap-1.5 rounded-full px-2.5 py-1 text-[11px] font-medium transition-opacity hover:opacity-90"
              style={{
                backgroundColor: "var(--accent-soft)",
                color: "var(--accent)",
                border: "1px solid var(--accent)",
              }}
            >
              <Download className="h-3 w-3" />
              <span>{updateBadge}</span>
            </button>
          )}

          {fpsHud && <FpsBadge enabled compact />}
        </div>

        {/* Win11 Window Controls */}
        <div className="flex h-[42px] items-center">
          <button
            type="button"
            aria-label="Minimize window"
            onClick={() => void windowMinimize()}
            className="flex h-[42px] w-[46px] cursor-pointer items-center justify-center text-muted transition-colors hover:bg-hover hover:text-fg"
          >
            <Minus className="h-3.5 w-3.5" />
          </button>

          <button
            type="button"
            aria-label={maximized ? "Restore window" : "Maximize window"}
            onClick={() => void handleToggleMaximize()}
            className="flex h-[42px] w-[46px] cursor-pointer items-center justify-center text-muted transition-colors hover:bg-hover hover:text-fg"
          >
            {maximized ? (
              <Copy className="h-3.5 w-3.5" />
            ) : (
              <Square className="h-3 w-3" />
            )}
          </button>

          <button
            type="button"
            aria-label="Close window"
            onClick={() => void windowClose()}
            className="flex h-[42px] w-[46px] cursor-pointer items-center justify-center text-muted transition-colors hover:bg-[#e81123] hover:text-white"
          >
            <X className="h-3.5 w-3.5" />
          </button>
        </div>
      </div>
    </header>
  );
}
