# Sourcetify Performance Budget & Toolchain Notes

Sourcetify targets native, zero-lag desktop responsiveness at **120fps** using `iced 0.14` (`wgpu`) and pure Rust backend workers.

## 1. Frame Time & Rendering Budget (120Hz Target)

- **Target Frame Rate**: 120 FPS (8.33 ms total wall-clock budget per frame)
- **Strict Frame Budget Breakdown**:
  - `update()` state & event processing: `<= 0.50 ms`
  - `view()` widget tree construction & layout: `<= 2.50 ms`
  - `wgpu` command encoding & GPU submission: `<= 3.50 ms`
  - Headroom / driver / compositor margin: `>= 1.83 ms`
- **Hard Rules**:
  - **Zero UI-thread I/O**: Never perform filesystem reads/writes, SQLite queries, HTTP requests, image decoding, or audio DSP on the `iced` UI thread. All such work runs on background Tokio tasks and communicates via bounded `UiCommand` / `CoreEvent` channels.
  - **Virtualized Lists**: Large track lists, playlists, and search results must render only visible viewport rows + a small overscan buffer.
  - **Minimal Per-Frame Allocations**: Reuse pre-formatted strings, cached `iced::widget::image::Handle`s, and cached color/gradient tokens. Avoid rebuilding massive static trees or decoding images inside `view()`.
  - **Lightweight Effects**: Avoid full-surface per-frame Gaussian blurs or heavy multi-pass drop shadows; prefer crisp 1px hairlines, subtle elevation fills, and pre-computed dominant-color tints.

## 2. Memory & Startup Budget

- **Idle Resident Memory (RSS / Working Set)**: `<= 80 MB` (UI + audio state + bounded in-memory LRU cache)
- **Cold Startup to First Interactive Frame**: `<= 400 ms` on Windows 11 SSD
- **Bounded Caches**:
  - In-memory artwork LRU cache is strictly capacity-bounded (e.g., <= 128 decoded/compressed entries or <= 32 MB).
  - SQLite runs in `WAL` mode off the UI thread with prepared statements.

## 3. Audio & Playback Responsiveness

- **Seekbar & Clock Interpolation**: Local monotonic clock interpolation runs between backend state ticks so the progress bar animates smoothly at 120Hz without polling the Spotify Web API or audio thread every frame.
- **Control Dispatch Latency**: Play/Pause/Skip/Seek commands are dispatched non-blockingly over bounded `mpsc` channels (`< 1 ms` enqueue).

## 4. Windows MSVC & Rust Toolchain Notes

- **Toolchain**: Rust `1.100.1` (`edition = "2024"`, `resolver = "3"`), `x86_64-pc-windows-msvc`.
- **Cargo PATH Note**: On systems where `%USERPROFILE%\.cargo\bin` is not in the default shell `PATH`, prepend it before running `cargo` or `rustc`:
  ```powershell
  $env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
  cargo check --workspace
  ```
- **Native `librespot` Feature Gate**: In Phase 1, `sourcetify-audio` gates `librespot` behind the optional `native-librespot` Cargo feature (off by default) so Windows MSVC builds stay fast and free of C/protobuf build-tool requirements during workspace iteration.
- **Release Profile**: Root `Cargo.toml` configures `[profile.release]` with `lto = "thin"`, `codegen-units = 1`, `opt-level = 3`, and `strip = true`.
