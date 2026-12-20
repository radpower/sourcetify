import { useEffect, useState } from "react";
import { Pause, Play, SkipBack, SkipForward, X } from "lucide-react";
import {
  getMiniPlayerSnapshot,
  mediaControl,
  toggleMiniPlayer,
  type MiniPlayerSnapshot,
} from "../lib/tauri";

const EMPTY_BARS = new Array(16).fill(0.08) as number[];

export function MiniPlayerWindow() {
  const [snap, setSnap] = useState<MiniPlayerSnapshot>({
    title: null,
    artist: null,
    bands: [0, 0, 0, 0, 0],
    bars24: new Array(24).fill(0),
    capturing: false,
  });
  const [pausedHint, setPausedHint] = useState(false);

  useEffect(() => {
    document.documentElement.style.backgroundColor = "#060609";
    document.body.style.backgroundColor = "#060609";
    let active = true;
    const poll = () => {
      void getMiniPlayerSnapshot()
        .then((next) => {
          if (active) setSnap(next);
        })
        .catch(() => {});
    };
    poll();
    const id = window.setInterval(poll, 65);
    return () => {
      active = false;
      window.clearInterval(id);
    };
  }, []);

  const bars =
    snap.bars24.length >= 16 ? snap.bars24.slice(0, 16) : EMPTY_BARS;

  return (
    <div
      data-tauri-drag-region
      className="flex h-screen w-screen flex-col justify-between overflow-hidden border p-3 select-none"
      style={{
        backgroundColor: "#060609",
        borderColor: "rgba(255,255,255,0.12)",
        color: "#f4f4f6",
      }}
    >
      {/* Top Row: Track info + Close */}
      <div
        data-tauri-drag-region
        className="flex items-start justify-between gap-2"
      >
        <div data-tauri-drag-region className="min-w-0 flex-1">
          <div
            data-tauri-drag-region
            className="truncate text-xs font-semibold tracking-tight"
          >
            {snap.title || "Sourcetify Mini-Player"}
          </div>
          <div
            data-tauri-drag-region
            className="truncate text-[11px]"
            style={{ color: "#9ca3af" }}
          >
            {snap.artist || "Waiting for Spotify playback…"}
          </div>
        </div>
        <button
          type="button"
          aria-label="Hide mini-player"
          onClick={() => void toggleMiniPlayer()}
          className="cursor-pointer rounded-md p-1 text-zinc-400 transition-colors hover:bg-white/10 hover:text-white"
        >
          <X className="h-3.5 w-3.5" />
        </button>
      </div>

      {/* Bottom Row: 16-bar live WASAPI visualizer + Media Controls */}
      <div className="flex min-w-0 items-end justify-between gap-2.5">
        <div className="flex h-8 min-w-0 flex-1 items-end gap-[2px]">
          {bars.map((val, idx) => (
            <span
              key={idx}
              className="min-w-[3px] flex-1 rounded-[2px] transition-[transform] duration-75"
              style={{
                height: "100%",
                transformOrigin: "bottom",
                transform: `scaleY(${Math.max(0.08, Math.min(1, val)).toFixed(2)})`,
                backgroundColor: "#7fe3c4",
                opacity: snap.capturing ? 0.92 : 0.35,
              }}
            />
          ))}
        </div>

        <div className="flex shrink-0 items-center gap-1">
          <button
            type="button"
            aria-label="Previous"
            onClick={() => void mediaControl("prev")}
            className="cursor-pointer rounded-lg p-1.5 text-zinc-300 hover:bg-white/10 hover:text-white"
          >
            <SkipBack className="h-3.5 w-3.5" />
          </button>
          <button
            type="button"
            aria-label="Play or Pause"
            onClick={() => {
              setPausedHint((p) => !p);
              void mediaControl("playpause");
            }}
            className="inline-flex h-7 w-7 cursor-pointer items-center justify-center rounded-full"
            style={{ backgroundColor: "#7fe3c4", color: "#050505" }}
          >
            {pausedHint ? (
              <Play className="h-3.5 w-3.5 translate-x-[0.5px] fill-current" />
            ) : (
              <Pause className="h-3.5 w-3.5 fill-current" />
            )}
          </button>
          <button
            type="button"
            aria-label="Next"
            onClick={() => void mediaControl("next")}
            className="cursor-pointer rounded-lg p-1.5 text-zinc-300 hover:bg-white/10 hover:text-white"
          >
            <SkipForward className="h-3.5 w-3.5" />
          </button>
        </div>
      </div>
    </div>
  );
}
