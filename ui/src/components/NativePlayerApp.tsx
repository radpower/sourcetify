import { useEffect, useRef, useState } from "react";
import {
  Copy,
  Disc3,
  ExternalLink,
  Heart,
  Home,
  Library,
  LogOut,
  Mic2,
  Minus,
  Pause,
  Play,
  Radio,
  Repeat,
  Search,
  Shuffle,
  SkipBack,
  SkipForward,
  Sliders,
  Square,
  Volume2,
  X,
} from "lucide-react";
import {
  DEFAULT_EQ_STATE,
  playerGetAuthStatus,
  playerGetEq,
  playerGetHomeFeed,
  playerGetLiked,
  playerGetLyrics,
  playerGetPlaylist,
  playerGetSnapshot,
  playerNext,
  playerOpenExternalUrl,
  playerPlayQueue,
  playerPrev,
  playerSearch,
  playerSeek,
  playerSetBackdrop,
  playerSetEq,
  playerSetRepeat,
  playerSetShuffle,
  playerSetVolume,
  playerSignOut,
  playerStartOauth,
  playerStartZeroconf,
  playerSubmitAuthCode,
  playerTogglePause,
  type AuthStatus,
  type EqState,
  type HomeFeed,
  type LyricsResult,
  type PlaybackSnapshot,
  type TrackItem,
} from "../lib/playerApi";
import {
  windowClose,
  windowMinimize,
  windowToggleMaximize,
} from "../lib/tauri";
import { SplineEqualizer } from "./SplineEqualizer";

type PlayerTab = "home" | "search" | "library" | "liked" | "lyrics" | "eq" | "focus";

function fmtMs(ms: number): string {
  const total = Math.max(0, Math.floor(ms / 1000));
  const m = Math.floor(total / 60);
  const s = total % 60;
  return `${m}:${String(s).padStart(2, "0")}`;
}

export function NativePlayerApp() {
  const [auth, setAuth] = useState<AuthStatus | null>(null);
  const [clientId, setClientId] = useState("");
  const [manualCode, setManualCode] = useState("");
  const [showManual, setShowManual] = useState(false);
  const [authMessage, setAuthMessage] = useState("");
  const [authError, setAuthError] = useState("");
  const [authBusy, setAuthBusy] = useState(false);

  const [tab, setTab] = useState<PlayerTab>("home");
  const [backdrop, setBackdrop] = useState<"acrylic" | "mica" | "solid">("acrylic");
  const [home, setHome] = useState<HomeFeed | null>(null);
  const [tracks, setTracks] = useState<TrackItem[]>([]);
  const [selectedTitle, setSelectedTitle] = useState("");
  const [searchQuery, setSearchQuery] = useState("");
  const [searchResults, setSearchResults] = useState<TrackItem[]>([]);
  const [lyrics, setLyrics] = useState<LyricsResult | null>(null);
  const [eq, setEq] = useState<EqState>(DEFAULT_EQ_STATE);

  const [snap, setSnap] = useState<PlaybackSnapshot>({
    session_ready: false,
    discovery_active: false,
    device_name: "Sourcetify Player",
    current_track: null,
    queue_index: 0,
    queue_len: 0,
    playing: false,
    loading: false,
    position_ms: 0,
    duration_ms: 0,
    volume: 75,
    shuffle: false,
    repeat: false,
    bars24: new Array(24).fill(0),
    last_error: null,
  });

  const lastLyricsTrackId = useRef("");

  const refreshAuthAndHome = async () => {
    const st = await playerGetAuthStatus();
    setAuth(st);
    if (st.client_id) setClientId((prev) => prev || st.client_id);
    if (st.has_token) {
      const feed = await playerGetHomeFeed().catch(() => null);
      if (feed) setHome(feed);
    }
  };

  useEffect(() => {
    document.documentElement.style.backgroundColor = "transparent";
    document.body.style.backgroundColor = "transparent";
    const rootEl = document.getElementById("root");
    if (rootEl) rootEl.style.backgroundColor = "transparent";
    void refreshAuthAndHome();
    void playerGetEq().then(setEq).catch(() => {});
  }, []);

  // Poll live PCM FFT + playback state
  useEffect(() => {
    let active = true;
    const id = window.setInterval(() => {
      void playerGetSnapshot()
        .then((next) => {
          if (!active) return;
          setSnap(next);
          if (next.session_ready) {
            setAuth((prev) => (prev && !prev.connected ? { ...prev, connected: true } : prev));
          }
        })
        .catch(() => {});
    }, 65);
    return () => {
      active = false;
      window.clearInterval(id);
    };
  }, []);

  // Re-check auth while waiting for loopback OAuth callback
  useEffect(() => {
    if (!auth?.awaiting_code || auth.connected) return;
    const id = window.setInterval(() => {
      void playerGetAuthStatus()
        .then((st) => {
          if (st.connected) {
            setAuth(st);
            setAuthMessage("Connected to Spotify!");
            setAuthError("");
            if (st.has_token) {
              void playerGetHomeFeed().then(setHome).catch(() => {});
            }
          }
        })
        .catch(() => {});
    }, 1500);
    return () => window.clearInterval(id);
  }, [auth?.awaiting_code, auth?.connected]);

  // Fetch synced lyrics automatically when track changes
  useEffect(() => {
    const cur = snap.current_track;
    if (!cur || cur.id === lastLyricsTrackId.current) return;
    lastLyricsTrackId.current = cur.id;
    void playerGetLyrics(
      cur.title,
      cur.artist,
      Math.round(cur.duration_ms / 1000),
    )
      .then(setLyrics)
      .catch(() => setLyrics(null));
  }, [snap.current_track]);

  const handleEqChange = (next: EqState) => {
    setEq(next);
    void playerSetEq(next).catch(() => {});
  };

  const handlePlayList = (list: TrackItem[], idx: number) => {
    void playerPlayQueue(list, idx).catch((err) => setAuthError(String(err)));
  };

  const handleSearch = (q: string) => {
    setSearchQuery(q);
    if (!q.trim()) {
      setSearchResults([]);
      return;
    }
    setTab("search");
    void playerSearch(q).then(setSearchResults).catch(() => {});
  };

  const activeLyricIdx = (() => {
    if (!lyrics || !lyrics.synced) return -1;
    let idx = -1;
    for (let i = 0; i < lyrics.lines.length; i++) {
      if (snap.position_ms >= lyrics.lines[i].time_ms) idx = i;
      else break;
    }
    return idx;
  })();

  const progress =
    snap.duration_ms > 0
      ? Math.max(0, Math.min(1, snap.position_ms / snap.duration_ms))
      : 0;

  const shellBg =
    backdrop === "solid"
      ? "#090b10"
      : backdrop === "mica"
        ? "rgba(10, 12, 18, 0.78)"
        : "rgba(9, 11, 16, 0.62)";

  return (
    <div
      className="flex h-screen w-screen flex-col overflow-hidden text-zinc-100 select-none"
      style={{
        backgroundColor: shellBg,
        backgroundImage:
          "radial-gradient(ellipse 75% 45% at 50% 0%, rgba(140,235,208,0.14) 0%, transparent 72%)",
      }}
    >
      {/* Top Frameless Liquid Glass Titlebar */}
      <div
        data-tauri-drag-region
        className="flex h-12 shrink-0 items-center justify-between gap-3 border-b px-4"
        style={{ borderColor: "rgba(255,255,255,0.08)" }}
      >
        <div data-tauri-drag-region className="flex items-center gap-2.5">
          <div
            className="flex h-6 w-6 items-center justify-center rounded-lg"
            style={{
              backgroundColor: "rgba(140,235,208,0.16)",
              border: "1px solid rgba(140,235,208,0.35)",
            }}
          >
            <Disc3 className="h-3.5 w-3.5 text-[#8cebd0]" />
          </div>
          <span
            data-tauri-drag-region
            className="text-sm font-bold tracking-tight"
          >
            Sourcetify Player
          </span>
          <span className="rounded-full border border-white/10 bg-white/5 px-2 py-0.5 font-mono text-[10px] text-[#8cebd0]">
            Native Rust
          </span>
        </div>

        {auth?.connected && (
          <div className="relative flex w-80 max-w-[38vw] items-center">
            <Search className="pointer-events-none absolute left-3 h-3.5 w-3.5 text-zinc-400" />
            <input
              type="text"
              value={searchQuery}
              onChange={(e) => handleSearch(e.target.value)}
              placeholder="Search tracks, artists…"
              className="w-full rounded-full border bg-black/30 py-1.5 pr-3 pl-9 text-xs text-white placeholder-zinc-500 outline-none focus:border-[#8cebd0]/60"
              style={{ borderColor: "rgba(255,255,255,0.12)" }}
            />
          </div>
        )}

        <div className="flex items-center gap-2">
          <div className="flex overflow-hidden rounded-full border border-white/10 bg-black/25 text-[10px]">
            {(["acrylic", "mica", "solid"] as const).map((m) => (
              <button
                key={m}
                type="button"
                onClick={() => {
                  setBackdrop(m);
                  void playerSetBackdrop(m);
                }}
                className="cursor-pointer px-2 py-1 capitalize transition-colors"
                style={{
                  backgroundColor:
                    backdrop === m ? "rgba(140,235,208,0.18)" : "transparent",
                  color: backdrop === m ? "#8cebd0" : "#9ca3af",
                }}
              >
                {m}
              </button>
            ))}
          </div>

          <button
            type="button"
            aria-label="Minimize"
            onClick={() => void windowMinimize()}
            className="cursor-pointer rounded-md p-1.5 text-zinc-400 hover:bg-white/10 hover:text-white"
          >
            <Minus className="h-3.5 w-3.5" />
          </button>
          <button
            type="button"
            aria-label="Maximize"
            onClick={() => void windowToggleMaximize()}
            className="cursor-pointer rounded-md p-1.5 text-zinc-400 hover:bg-white/10 hover:text-white"
          >
            <Square className="h-3 w-3" />
          </button>
          <button
            type="button"
            aria-label="Close"
            onClick={() => void windowClose()}
            className="cursor-pointer rounded-md p-1.5 text-zinc-400 hover:bg-red-500/80 hover:text-white"
          >
            <X className="h-3.5 w-3.5" />
          </button>
        </div>
      </div>

      {/* Onboarding: Coding Authentication (OAuth PKCE) + Zeroconf */}
      {!auth?.connected ? (
        <div className="flex flex-1 items-center justify-center p-6">
          <div
            className="flex w-full max-w-lg flex-col gap-5 rounded-3xl border p-7"
            style={{
              background:
                "linear-gradient(180deg, rgba(255,255,255,0.08) 0%, rgba(10,13,20,0.78) 100%)",
              borderColor: "rgba(255,255,255,0.14)",
              boxShadow: "0 24px 64px rgba(0,0,0,0.45)",
            }}
          >
            <div>
              <h1 className="text-xl font-bold tracking-tight text-white">
                Connect Spotify (Coding Auth / PKCE)
              </h1>
              <p className="mt-1 text-xs leading-relaxed text-zinc-400">
                Requires <strong>Spotify Premium</strong>. Authenticate securely
                with OAuth 2.0 Authorization Code + PKCE — no password is ever
                stored.
              </p>
            </div>

            <div className="flex flex-col gap-2">
              <div className="flex items-center justify-between text-[11px] text-zinc-400">
                <span>Redirect URI for Spotify Developer Dashboard</span>
                <button
                  type="button"
                  onClick={() =>
                    void playerOpenExternalUrl(
                      "https://developer.spotify.com/dashboard",
                    )
                  }
                  className="inline-flex cursor-pointer items-center gap-1 text-[#8cebd0] hover:underline"
                >
                  Open Dashboard <ExternalLink className="h-3 w-3" />
                </button>
              </div>
              <div className="flex items-center justify-between gap-2 rounded-xl border border-white/10 bg-black/35 px-3 py-2 font-mono text-xs text-zinc-200">
                <span className="truncate">http://127.0.0.1:43821/callback</span>
                <button
                  type="button"
                  onClick={() =>
                    void navigator.clipboard?.writeText(
                      "http://127.0.0.1:43821/callback",
                    )
                  }
                  className="inline-flex cursor-pointer items-center gap-1 rounded-md border border-white/10 bg-white/5 px-2 py-1 text-[10px] hover:border-[#8cebd0]"
                >
                  <Copy className="h-3 w-3" /> Copy
                </button>
              </div>
            </div>

            <label className="flex flex-col gap-1.5">
              <span className="text-xs font-medium text-zinc-300">
                Spotify App Client ID
              </span>
              <input
                type="text"
                value={clientId}
                onChange={(e) => setClientId(e.target.value)}
                placeholder="Paste your 32-char Client ID…"
                className="rounded-xl border border-white/12 bg-black/35 px-3.5 py-2.5 font-mono text-xs text-white placeholder-zinc-500 outline-none focus:border-[#8cebd0]"
              />
            </label>

            <button
              type="button"
              disabled={authBusy}
              onClick={() => {
                setAuthBusy(true);
                setAuthError("");
                setAuthMessage("");
                void playerStartOauth(clientId)
                  .then(() => {
                    setAuthMessage(
                      "Browser opened. Approve access in Spotify to auto-connect (or paste the code below).",
                    );
                    setShowManual(true);
                    void refreshAuthAndHome();
                  })
                  .catch((e) => setAuthError(String(e)))
                  .finally(() => setAuthBusy(false));
              }}
              className="w-full cursor-pointer rounded-full bg-[#8cebd0] py-2.5 text-sm font-bold text-[#051410] transition hover:brightness-105 disabled:opacity-50"
            >
              {authBusy
                ? "Starting OAuth PKCE…"
                : "Connect with Spotify (OAuth PKCE)"}
            </button>

            <div className="flex flex-col gap-2">
              <button
                type="button"
                onClick={() => setShowManual((s) => !s)}
                className="cursor-pointer text-left text-xs text-zinc-400 hover:text-white"
              >
                {showManual ? "▾" : "▸"} Manual Code Auth (paste code or callback URL)
              </button>
              {showManual && (
                <div className="flex gap-2">
                  <input
                    type="text"
                    value={manualCode}
                    onChange={(e) => setManualCode(e.target.value)}
                    placeholder="code=AQB… or full callback URL"
                    className="flex-1 rounded-xl border border-white/12 bg-black/35 px-3 py-2 font-mono text-xs text-white outline-none focus:border-[#8cebd0]"
                  />
                  <button
                    type="button"
                    onClick={() => {
                      setAuthError("");
                      void playerSubmitAuthCode(manualCode)
                        .then((st) => {
                          setAuth(st);
                          setAuthMessage("Connected!");
                          void playerGetHomeFeed().then(setHome).catch(() => {});
                        })
                        .catch((e) => setAuthError(String(e)));
                    }}
                    className="cursor-pointer rounded-xl border border-[#8cebd0]/40 bg-[#8cebd0]/15 px-3.5 py-2 text-xs font-semibold text-[#8cebd0]"
                  >
                    Verify Code
                  </button>
                </div>
              )}
            </div>

            <div className="flex items-center gap-3 text-[11px] text-zinc-500">
              <div className="h-px flex-1 bg-white/10" />
              OR
              <div className="h-px flex-1 bg-white/10" />
            </div>

            <button
              type="button"
              onClick={() => {
                setAuthError("");
                void playerStartZeroconf(clientId)
                  .then(() =>
                    setAuthMessage(
                      "Spotify Connect active! Open Spotify on your phone/PC and pick 'Sourcetify Player'.",
                    ),
                  )
                  .catch((e) => setAuthError(String(e)));
              }}
              className="inline-flex w-full cursor-pointer items-center justify-center gap-2 rounded-full border border-white/14 bg-white/5 py-2 text-xs font-semibold text-zinc-200 hover:bg-white/10"
            >
              <Radio className="h-3.5 w-3.5 text-[#8cebd0]" />
              Connect via Spotify Connect (Zeroconf — No Client ID)
            </button>

            {authMessage && (
              <div className="rounded-xl border border-[#8cebd0]/25 bg-[#8cebd0]/10 px-3 py-2 text-xs text-[#aef2df]">
                {authMessage}
              </div>
            )}
            {(authError || snap.last_error) && (
              <div className="rounded-xl border border-red-400/30 bg-red-500/10 px-3 py-2 text-xs text-red-200">
                {authError || snap.last_error}
              </div>
            )}
          </div>
        </div>
      ) : (
        /* Main Rustify-Style Liquid Glass Workspace */
        <div className="flex min-h-0 flex-1 overflow-hidden">
          {/* Icon-Only Compact Rail */}
          <aside
            className="flex w-[70px] shrink-0 flex-col items-center justify-between border-r py-4"
            style={{ borderColor: "rgba(255,255,255,0.08)" }}
          >
            <div className="flex flex-col items-center gap-2">
              {(
                [
                  { id: "home", icon: Home, label: "Home" },
                  { id: "search", icon: Search, label: "Search" },
                  { id: "library", icon: Library, label: "Library" },
                  { id: "liked", icon: Heart, label: "Liked" },
                  { id: "lyrics", icon: Mic2, label: "Lyrics" },
                  { id: "eq", icon: Sliders, label: "Equalizer" },
                  { id: "focus", icon: Disc3, label: "Focus" },
                ] as const
              ).map(({ id, icon: Icon, label }) => {
                const active = tab === id;
                return (
                  <button
                    key={id}
                    type="button"
                    title={label}
                    aria-label={label}
                    onClick={() => {
                      setTab(id);
                      if (id === "liked") {
                        setSelectedTitle("Liked Songs");
                        void playerGetLiked().then(setTracks).catch(() => {});
                      }
                    }}
                    className="flex h-10 w-10 cursor-pointer items-center justify-center rounded-xl transition-all"
                    style={{
                      backgroundColor: active
                        ? "rgba(140,235,208,0.16)"
                        : "transparent",
                      color: active ? "#8cebd0" : "#9ca3af",
                    }}
                  >
                    <Icon className="h-4.5 w-4.5" />
                  </button>
                );
              })}
            </div>

            <button
              type="button"
              title="Sign Out"
              aria-label="Sign Out"
              onClick={() => {
                void playerSignOut().then((st) => {
                  setAuth(st);
                  setHome(null);
                  setTracks([]);
                });
              }}
              className="flex h-10 w-10 cursor-pointer items-center justify-center rounded-xl text-zinc-400 hover:bg-red-500/20 hover:text-red-300"
            >
              <LogOut className="h-4 w-4" />
            </button>
          </aside>

          {/* Main Stage */}
          <main className="min-h-0 flex-1 overflow-y-auto p-6 pb-28">
            {tab === "eq" && (
              <SplineEqualizer eq={eq} onChange={handleEqChange} />
            )}

            {tab === "home" && (
              <div className="flex flex-col gap-6">
                <div>
                  <h1 className="text-2xl font-bold tracking-tight text-white">
                    {home
                      ? `Welcome back, ${home.profile.display_name}`
                      : "Spotify Connect Active"}
                  </h1>
                  <p className="text-xs text-zinc-400">
                    Native Rust `librespot` playback · {snap.session_ready ? "Engine Ready" : "Waiting for session…"}
                  </p>
                </div>

                {home?.recently_played && home.recently_played.length > 0 && (
                  <section className="flex flex-col gap-3">
                    <h2 className="text-sm font-semibold text-zinc-200">
                      Recently Played
                    </h2>
                    <div className="grid grid-cols-2 gap-3 lg:grid-cols-3">
                      {home.recently_played.slice(0, 6).map((t, i) => (
                        <button
                          key={`${t.id}-${i}`}
                          type="button"
                          onClick={() => handlePlayList(home.recently_played, i)}
                          className="group flex cursor-pointer items-center gap-3 rounded-2xl border p-2 text-left transition hover:bg-white/10"
                          style={{
                            backgroundColor: "rgba(255,255,255,0.04)",
                            borderColor: "rgba(255,255,255,0.08)",
                          }}
                        >
                          {t.cover ? (
                            <img
                              src={t.cover}
                              alt=""
                              className="h-12 w-12 rounded-xl object-cover"
                            />
                          ) : (
                            <div className="flex h-12 w-12 items-center justify-center rounded-xl bg-white/10">
                              <Disc3 className="h-5 w-5 text-[#8cebd0]" />
                            </div>
                          )}
                          <div className="min-w-0 flex-1">
                            <div className="truncate text-xs font-semibold text-white">
                              {t.title}
                            </div>
                            <div className="truncate text-[11px] text-zinc-400">
                              {t.artist}
                            </div>
                          </div>
                        </button>
                      ))}
                    </div>
                  </section>
                )}

                {home?.playlists && home.playlists.length > 0 && (
                  <section className="flex flex-col gap-3">
                    <h2 className="text-sm font-semibold text-zinc-200">
                      Your Playlists
                    </h2>
                    <div className="grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-4">
                      {home.playlists.map((pl) => (
                        <button
                          key={pl.id}
                          type="button"
                          onClick={() => {
                            setSelectedTitle(pl.name);
                            setTab("liked");
                            void playerGetPlaylist(pl.id)
                              .then(setTracks)
                              .catch(() => {});
                          }}
                          className="flex cursor-pointer flex-col gap-2 rounded-2xl border p-3 text-left transition hover:bg-white/10"
                          style={{
                            backgroundColor: "rgba(255,255,255,0.04)",
                            borderColor: "rgba(255,255,255,0.08)",
                          }}
                        >
                          {pl.cover ? (
                            <img
                              src={pl.cover}
                              alt=""
                              className="aspect-square w-full rounded-xl object-cover"
                            />
                          ) : (
                            <div className="flex aspect-square w-full items-center justify-center rounded-xl bg-white/10">
                              <Library className="h-6 w-6 text-zinc-400" />
                            </div>
                          )}
                          <div className="truncate text-xs font-semibold text-white">
                            {pl.name}
                          </div>
                          <div className="text-[10px] text-zinc-400">
                            {pl.track_count} tracks
                          </div>
                        </button>
                      ))}
                    </div>
                  </section>
                )}
              </div>
            )}

            {(tab === "search" || tab === "liked" || tab === "library") && (
              <div className="flex flex-col gap-3">
                <h2 className="text-lg font-bold text-white">
                  {tab === "search"
                    ? `Search: ${searchQuery || "…"}`
                    : selectedTitle || "Your Library"}
                </h2>
                <div className="flex flex-col gap-1">
                  {(tab === "search" ? searchResults : tracks).map((t, i, list) => (
                    <button
                      key={`${t.id}-${i}`}
                      type="button"
                      onClick={() => handlePlayList(list, i)}
                      className="flex cursor-pointer items-center gap-3 rounded-xl px-3 py-2 text-left transition hover:bg-white/8"
                    >
                      {t.cover ? (
                        <img
                          src={t.cover}
                          alt=""
                          className="h-10 w-10 rounded-lg object-cover"
                        />
                      ) : (
                        <div className="flex h-10 w-10 items-center justify-center rounded-lg bg-white/10">
                          <Disc3 className="h-4 w-4 text-[#8cebd0]" />
                        </div>
                      )}
                      <div className="min-w-0 flex-1">
                        <div className="truncate text-xs font-semibold text-white">
                          {t.title}
                        </div>
                        <div className="truncate text-[11px] text-zinc-400">
                          {t.artist} · {t.album}
                        </div>
                      </div>
                      <span className="font-mono text-[11px] text-zinc-500 tabular-nums">
                        {fmtMs(t.duration_ms)}
                      </span>
                    </button>
                  ))}
                </div>
              </div>
            )}

            {tab === "lyrics" && (
              <div
                className="flex min-h-[60vh] flex-col items-center justify-center gap-5 py-10 text-center"
                style={{
                  maskImage:
                    "linear-gradient(to bottom, transparent 0%, #000 16%, #000 84%, transparent 100%)",
                  WebkitMaskImage:
                    "linear-gradient(to bottom, transparent 0%, #000 16%, #000 84%, transparent 100%)",
                }}
              >
                {lyrics && lyrics.lines.length > 0 ? (
                  lyrics.lines.map((line, i) => {
                    const active = lyrics.synced && i === activeLyricIdx;
                    return (
                      <button
                        key={`${line.time_ms}-${i}`}
                        type="button"
                        onClick={() => {
                          if (lyrics.synced) void playerSeek(line.time_ms);
                        }}
                        className="cursor-pointer transition-all duration-200"
                        style={{
                          fontSize: active ? "28px" : "20px",
                          fontWeight: active ? 700 : 500,
                          color: active
                            ? "#ffffff"
                            : "rgba(255,255,255,0.34)",
                          transform: active ? "scale(1.03)" : "scale(1)",
                        }}
                      >
                        {line.text || "♪"}
                      </button>
                    );
                  })
                ) : (
                  <p className="text-sm text-zinc-400">
                    No synced lyrics found for this track.
                  </p>
                )}
              </div>
            )}

            {tab === "focus" && (
              <div className="flex min-h-[62vh] flex-col items-center justify-center gap-5">
                {snap.current_track?.cover ? (
                  <img
                    src={snap.current_track.cover}
                    alt=""
                    className="h-72 w-72 rounded-3xl border border-white/15 object-cover shadow-2xl"
                  />
                ) : (
                  <div className="flex h-72 w-72 items-center justify-center rounded-3xl border border-white/15 bg-white/5">
                    <Disc3 className="h-16 w-16 text-[#8cebd0]/70" />
                  </div>
                )}
                <div className="text-center">
                  <div className="text-2xl font-bold text-white">
                    {snap.current_track?.title || "Nothing playing"}
                  </div>
                  <div className="text-sm text-zinc-400">
                    {snap.current_track?.artist || "Select a track to begin"}
                  </div>
                </div>
              </div>
            )}
          </main>
        </div>
      )}

      {/* Floating Liquid Glass Playback Dock */}
      {auth?.connected && (
        <div className="pointer-events-none fixed inset-x-0 bottom-3 flex justify-center px-4">
          <div
            className="pointer-events-auto flex w-full max-w-5xl items-center justify-between gap-4 rounded-3xl border px-4 py-2.5"
            style={{
              background:
                "linear-gradient(180deg, rgba(255,255,255,0.11) 0%, rgba(12,16,24,0.86) 100%)",
              borderColor: "rgba(255,255,255,0.16)",
              boxShadow:
                "inset 0 1px 0 rgba(255,255,255,0.18), 0 16px 40px rgba(0,0,0,0.52)",
              backdropFilter: "blur(20px)",
            }}
          >
            {/* Track Meta */}
            <div className="flex w-52 min-w-0 items-center gap-3">
              {snap.current_track?.cover ? (
                <img
                  src={snap.current_track.cover}
                  alt=""
                  className="h-10 w-10 rounded-xl object-cover"
                />
              ) : (
                <div className="flex h-10 w-10 items-center justify-center rounded-xl bg-white/10">
                  <Disc3 className="h-4 w-4 text-[#8cebd0]" />
                </div>
              )}
              <div className="min-w-0">
                <div className="truncate text-xs font-semibold text-white">
                  {snap.current_track?.title || "Sourcetify Player"}
                </div>
                <div className="truncate text-[11px] text-zinc-400">
                  {snap.current_track?.artist || "Ready"}
                </div>
              </div>
            </div>

            {/* Center Controls + Progressive PCM FFT Seekbar Spectrum */}
            <div className="flex flex-1 flex-col items-center gap-1.5">
              <div className="flex items-center gap-3">
                <button
                  type="button"
                  onClick={() => void playerSetShuffle(!snap.shuffle)}
                  className="cursor-pointer"
                  style={{ color: snap.shuffle ? "#8cebd0" : "#9ca3af" }}
                >
                  <Shuffle className="h-3.5 w-3.5" />
                </button>
                <button
                  type="button"
                  onClick={() => void playerPrev()}
                  className="cursor-pointer text-zinc-300 hover:text-white"
                >
                  <SkipBack className="h-4 w-4" />
                </button>
                <button
                  type="button"
                  onClick={() => void playerTogglePause()}
                  className="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-full bg-[#8cebd0] text-[#051410]"
                >
                  {snap.playing ? (
                    <Pause className="h-4 w-4 fill-current" />
                  ) : (
                    <Play className="h-4 w-4 translate-x-[0.5px] fill-current" />
                  )}
                </button>
                <button
                  type="button"
                  onClick={() => void playerNext()}
                  className="cursor-pointer text-zinc-300 hover:text-white"
                >
                  <SkipForward className="h-4 w-4" />
                </button>
                <button
                  type="button"
                  onClick={() => void playerSetRepeat(!snap.repeat)}
                  className="cursor-pointer"
                  style={{ color: snap.repeat ? "#8cebd0" : "#9ca3af" }}
                >
                  <Repeat className="h-3.5 w-3.5" />
                </button>
              </div>

              <div className="flex w-full max-w-md items-center gap-2 font-mono text-[10px] text-zinc-400 tabular-nums">
                <span>{fmtMs(snap.position_ms)}</span>
                <div className="relative flex-1">
                  {/* Progressive 24-band PCM FFT Spectrum */}
                  <div className="pointer-events-none mb-0.5 flex h-3.5 items-end gap-[2px]">
                    {snap.bars24.map((v, i) => {
                      const barNorm = (i + 0.5) / 24;
                      const visible = barNorm <= progress || snap.playing && progress === 0;
                      return (
                        <span
                          key={i}
                          className="h-full flex-1 origin-bottom rounded-t-[1px]"
                          style={{
                            backgroundColor: eq.underwater
                              ? "#38bdf8"
                              : "#8cebd0",
                            opacity: visible ? 0.85 : 0,
                            transform: `scaleY(${Math.max(0.14, Math.min(1, v)).toFixed(2)})`,
                          }}
                        />
                      );
                    })}
                  </div>
                  <div
                    className="relative h-1.5 w-full cursor-pointer rounded-full bg-white/15"
                    onClick={(e) => {
                      const r = e.currentTarget.getBoundingClientRect();
                      if (r.width > 0 && snap.duration_ms > 0) {
                        const pct = Math.max(
                          0,
                          Math.min(1, (e.clientX - r.left) / r.width),
                        );
                        void playerSeek(Math.round(pct * snap.duration_ms));
                      }
                    }}
                  >
                    <div
                      className="h-full rounded-full"
                      style={{
                        width: `${(progress * 100).toFixed(1)}%`,
                        backgroundColor: eq.underwater ? "#38bdf8" : "#8cebd0",
                      }}
                    />
                  </div>
                </div>
                <span>{fmtMs(snap.duration_ms)}</span>
              </div>
            </div>

            {/* Right Controls */}
            <div className="flex w-44 items-center justify-end gap-2">
              <button
                type="button"
                aria-label="Lyrics"
                onClick={() => setTab(tab === "lyrics" ? "home" : "lyrics")}
                className="cursor-pointer p-1"
                style={{ color: tab === "lyrics" ? "#8cebd0" : "#9ca3af" }}
              >
                <Mic2 className="h-4 w-4" />
              </button>
              <button
                type="button"
                aria-label="Equalizer"
                onClick={() => setTab(tab === "eq" ? "home" : "eq")}
                className="cursor-pointer p-1"
                style={{ color: tab === "eq" ? "#8cebd0" : "#9ca3af" }}
              >
                <Sliders className="h-4 w-4" />
              </button>
              <Volume2 className="h-3.5 w-3.5 text-zinc-400" />
              <input
                type="range"
                min={0}
                max={100}
                value={snap.volume}
                onChange={(e) => void playerSetVolume(Number(e.target.value))}
                className="w-20 cursor-pointer accent-[#8cebd0]"
              />
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
