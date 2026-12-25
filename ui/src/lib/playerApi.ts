import { invoke } from "@tauri-apps/api/core";

export interface AuthStartInfo {
  authorize_url: string;
  redirect_uri: string;
  state: string;
}

export interface AuthStatus {
  connected: boolean;
  client_id: string;
  auth_mode: string | null;
  awaiting_code: boolean;
  redirect_uri: string;
  has_token: boolean;
}

export interface TrackItem {
  id: string;
  uri: string;
  title: string;
  artist: string;
  album: string;
  cover: string | null;
  duration_ms: number;
}

export interface PlaylistSummary {
  id: string;
  name: string;
  cover: string | null;
  track_count: number;
}

export interface UserProfile {
  display_name: string;
  email: string | null;
  product: string | null;
  avatar: string | null;
}

export interface HomeFeed {
  profile: UserProfile;
  recently_played: TrackItem[];
  top_tracks: TrackItem[];
  playlists: PlaylistSummary[];
}

export interface LyricLine {
  time_ms: number;
  text: string;
}

export interface LyricsResult {
  synced: boolean;
  lines: LyricLine[];
}

export interface PlaybackSnapshot {
  session_ready: boolean;
  discovery_active: boolean;
  device_name: string;
  current_track: TrackItem | null;
  queue_index: number;
  queue_len: number;
  playing: boolean;
  loading: boolean;
  position_ms: number;
  duration_ms: number;
  volume: number;
  shuffle: boolean;
  repeat: boolean;
  bars24: number[];
  last_error: string | null;
}

export interface EqState {
  enabled: boolean;
  underwater: boolean;
  underwater_cutoff_hz: number;
  preset: string;
  gains_db: number[];
}

export const EQ_BAND_LABELS = [
  "32",
  "64",
  "125",
  "250",
  "500",
  "1k",
  "2k",
  "4k",
  "8k",
  "16k",
] as const;

export const DEFAULT_EQ_STATE: EqState = {
  enabled: true,
  underwater: false,
  underwater_cutoff_hz: 420,
  preset: "flat",
  gains_db: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
};

function isTauri(): boolean {
  return (
    typeof window !== "undefined" &&
    ("__TAURI_INTERNALS__" in window || "__TAURI__" in window)
  );
}

const PREVIEW_TRACKS: TrackItem[] = [
  {
    id: "p1",
    uri: "spotify:track:demo1",
    title: "Midnight Signal",
    artist: "Glass Collective",
    album: "Liquid Horizon",
    cover: null,
    duration_ms: 214000,
  },
  {
    id: "p2",
    uri: "spotify:track:demo2",
    title: "Submerged Echoes",
    artist: "Deep Wave",
    album: "Underwater Sessions",
    cover: null,
    duration_ms: 196000,
  },
];

let previewEq: EqState = { ...DEFAULT_EQ_STATE };

export async function playerGetAuthStatus(): Promise<AuthStatus> {
  if (!isTauri()) {
    return {
      connected: false,
      client_id: "",
      auth_mode: null,
      awaiting_code: false,
      redirect_uri: "http://127.0.0.1:43821/callback",
      has_token: false,
    };
  }
  return invoke<AuthStatus>("player_get_auth_status");
}

export async function playerStartOauth(clientId: string): Promise<AuthStartInfo> {
  if (!isTauri()) {
    return {
      authorize_url: "https://accounts.spotify.com/authorize",
      redirect_uri: "http://127.0.0.1:43821/callback",
      state: "preview",
    };
  }
  return invoke<AuthStartInfo>("player_start_oauth", { clientId });
}

export async function playerSubmitAuthCode(
  codeOrUrl: string,
): Promise<AuthStatus> {
  if (!isTauri()) {
    return {
      connected: true,
      client_id: "preview",
      auth_mode: "oauth_pkce",
      awaiting_code: false,
      redirect_uri: "http://127.0.0.1:43821/callback",
      has_token: true,
    };
  }
  return invoke<AuthStatus>("player_submit_auth_code", { codeOrUrl });
}

export async function playerStartZeroconf(clientId?: string): Promise<void> {
  if (!isTauri()) return;
  return invoke<void>("player_start_zeroconf", { clientId: clientId ?? null });
}

export async function playerSignOut(): Promise<AuthStatus> {
  if (!isTauri()) {
    return {
      connected: false,
      client_id: "",
      auth_mode: null,
      awaiting_code: false,
      redirect_uri: "http://127.0.0.1:43821/callback",
      has_token: false,
    };
  }
  return invoke<AuthStatus>("player_sign_out");
}

export async function playerGetHomeFeed(): Promise<HomeFeed> {
  if (!isTauri()) {
    return {
      profile: {
        display_name: "Preview Listener",
        email: null,
        product: "premium",
        avatar: null,
      },
      recently_played: PREVIEW_TRACKS,
      top_tracks: PREVIEW_TRACKS,
      playlists: [
        { id: "pl1", name: "Liquid Glass Cuts", cover: null, track_count: 24 },
      ],
    };
  }
  return invoke<HomeFeed>("player_get_home_feed");
}

export async function playerSearch(query: string): Promise<TrackItem[]> {
  if (!isTauri()) return PREVIEW_TRACKS;
  return invoke<TrackItem[]>("player_search", { query });
}

export async function playerGetLiked(): Promise<TrackItem[]> {
  if (!isTauri()) return PREVIEW_TRACKS;
  return invoke<TrackItem[]>("player_get_liked");
}

export async function playerGetPlaylist(
  playlistId: string,
): Promise<TrackItem[]> {
  if (!isTauri()) return PREVIEW_TRACKS;
  return invoke<TrackItem[]>("player_get_playlist", { playlistId });
}

export async function playerGetLyrics(
  title: string,
  artist: string,
  durationSec: number,
): Promise<LyricsResult> {
  if (!isTauri()) {
    return {
      synced: true,
      lines: [
        { time_ms: 0, text: "Floating through frosted glass" },
        { time_ms: 4000, text: "Signals bend beneath the tide" },
        { time_ms: 8000, text: "Pure Rust keeps the rhythm tight" },
      ],
    };
  }
  return invoke<LyricsResult>("player_get_lyrics", {
    title,
    artist,
    durationSec,
  });
}

export async function playerPlayQueue(
  tracks: TrackItem[],
  startIndex: number,
): Promise<void> {
  if (!isTauri()) return;
  return invoke<void>("player_play_queue", { tracks, startIndex });
}

export async function playerTogglePause(): Promise<void> {
  if (!isTauri()) return;
  return invoke<void>("player_toggle_pause");
}

export async function playerNext(): Promise<void> {
  if (!isTauri()) return;
  return invoke<void>("player_next");
}

export async function playerPrev(): Promise<void> {
  if (!isTauri()) return;
  return invoke<void>("player_prev");
}

export async function playerSeek(positionMs: number): Promise<void> {
  if (!isTauri()) return;
  return invoke<void>("player_seek", { positionMs });
}

export async function playerSetVolume(volume: number): Promise<void> {
  if (!isTauri()) return;
  return invoke<void>("player_set_volume", { volume });
}

export async function playerSetShuffle(enabled: boolean): Promise<void> {
  if (!isTauri()) return;
  return invoke<void>("player_set_shuffle", { enabled });
}

export async function playerSetRepeat(enabled: boolean): Promise<void> {
  if (!isTauri()) return;
  return invoke<void>("player_set_repeat", { enabled });
}

export async function playerGetSnapshot(): Promise<PlaybackSnapshot> {
  if (!isTauri()) {
    return {
      session_ready: false,
      discovery_active: false,
      device_name: "Sourcetify Player",
      current_track: PREVIEW_TRACKS[0],
      queue_index: 0,
      queue_len: PREVIEW_TRACKS.length,
      playing: true,
      loading: false,
      position_ms: 68000,
      duration_ms: 214000,
      volume: 75,
      shuffle: false,
      repeat: false,
      bars24: new Array(24).fill(0.32),
      last_error: null,
    };
  }
  return invoke<PlaybackSnapshot>("player_get_snapshot");
}

export async function playerGetEq(): Promise<EqState> {
  if (!isTauri()) return previewEq;
  return invoke<EqState>("player_get_eq");
}

export async function playerSetEq(eq: EqState): Promise<EqState> {
  previewEq = eq;
  if (!isTauri()) return eq;
  return invoke<EqState>("player_set_eq", { eq });
}

export async function playerSetBackdrop(
  mode: "acrylic" | "mica" | "solid",
): Promise<void> {
  if (!isTauri()) return;
  return invoke<void>("player_set_backdrop", { mode });
}

export async function playerOpenExternalUrl(url: string): Promise<void> {
  if (!isTauri()) {
    window.open(url, "_blank", "noopener");
    return;
  }
  return invoke<void>("player_open_external_url", { url });
}
