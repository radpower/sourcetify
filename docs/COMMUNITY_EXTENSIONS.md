# Sourcetify Community Extensions SDK (`v0.5.0`)

Sourcetify lets anyone write, import, share, and hot-inject **Community Extensions** directly into the official Windows Spotify Desktop client (`xpui.spa`) — either from the built-in **Extensions** studio (`+ New Extension`, `Import .js / .zip`, `Open Folder`) or by dropping plugins into `%LOCALAPPDATA%\Sourcetify\extensions\`.

Each enabled extension is:
- Bundled cleanly inside an isolated error-boundary IIFE:
  `(function(Sourcetify){ try { ... } catch (err) { console.error("[Sourcetify Plugin]", id, err); } })(window.__sourcetifyApi);`
- Paired with optional custom CSS appended into `/sourcetify/theme.css` (and maintained in `<style id="sourcetify-runtime-override">`).

---

## 1. Plugin Folder Layout (`%LOCALAPPDATA%\Sourcetify\extensions\`)

Sourcetify scans `%LOCALAPPDATA%\Sourcetify\extensions\` for:

1. **Folder plugins** (recommended for JS + CSS + sharing):
   ```text
   %LOCALAPPDATA%\Sourcetify\extensions\
     my-cool-plugin\
       manifest.json
       index.js
       style.css        (optional)
   ```
2. **Single-file `.js` plugins**:
   ```text
   %LOCALAPPDATA%\Sourcetify\extensions\
     quick-now-playing.js
   ```

### Extension ID Rules & Security Constraints
- `id` must be lowercase ASCII kebab-case (`[a-z0-9-]`), `2..=48` characters, starting and ending with an alphanumeric character (`a-z` or `0-9`).
- Entry paths (`entry_js`, `entry_css`) must be relative paths within the plugin directory (`..`, absolute paths, and backslashes are rejected).
- File size limits: max **512 KiB** per entry file (`index.js` / `style.css`), max **2 MiB** extracted total for imported `.zip` bundles.

---

## 2. `manifest.json` Schema

```json
{
  "id": "now-playing-toast",
  "name": "Now Playing Toast",
  "version": "1.0.0",
  "author": "radpower",
  "description": "Displays a sleek floating toast whenever the active Spotify track changes.",
  "category": "Community",
  "entry_js": "index.js",
  "entry_css": "style.css"
}
```

- `category` defaults to `"Community"` if omitted.
- `entry_js` defaults to `"index.js"` and `entry_css` defaults to `"style.css"` if omitted.

---

## 3. Single-File `.js` Header Metadata (`// @name` etc.)

When importing or dropping a standalone `.js` file, Sourcetify automatically extracts optional header comments at the top of the file and generates `manifest.json`:

```js
// @id now-playing-toast
// @name Now Playing Toast
// @version 1.0.0
// @author radpower
// @description Shows a subtle toast when the active track changes.

let lastTrack = "";
Sourcetify.onDomChange(() => {
  const track = Sourcetify.getCurrentTrack();
  if (!track || !track.title) return;
  const key = `${track.title} — ${track.artist}`;
  if (key !== lastTrack) {
    lastTrack = key;
    Sourcetify.showToast(`Now Playing: ${key}`);
  }
});
```

Supported header tags: `// @id`, `// @name`, `// @version`, `// @author`, `// @description`, `// @category`. If omitted, the filename is slugified into a valid kebab-case `id` and title-cased for `name`.

---

## 4. Sharing Extensions as `.zip` Bundles

To share a plugin with others:
1. Zip the plugin folder contents (`manifest.json`, `index.js`, and optional `style.css`) — either directly at the archive root or inside one top-level folder (`my-plugin/manifest.json`).
2. Share the `.zip` file. Anyone can import it in one click via **Extensions -> Import .js / .zip**.
3. Sourcetify validates `manifest.json`, rejects zip-slip (`..`) paths, enforces the 2 MiB extracted size cap, and auto-enables the imported extension.

---

## 5. `window.__sourcetifyApi` (and `window.Sourcetify`) SDK Reference

Inside Spotify Desktop, every plugin receives `Sourcetify` as its IIFE parameter (`window.__sourcetifyApi` / `window.Sourcetify`):

| Property / Method | Signature | Description |
| :--- | :--- | :--- |
| `Sourcetify.version` | `string` | Active Sourcetify patcher runtime version (e.g. `"0.5.0"`). |
| `Sourcetify.themeId` | `string` | Active Sourcetify theme ID (e.g. `"noir-emerald"`, `"cyberpunk-2077"`). |
| `Sourcetify.config` | `object` | Read-only snapshot of active `themeId`, `motionProfile`, `enabledExtensions`, `playerBarStyle`, `buttonStyle`, `pfpFrameStyle`. |
| `Sourcetify.onDomChange(fn)` | `(fn: () => void) => () => void` | Registers a callback on Sourcetify's shared debounced `MutationObserver` (also invoked immediately once). Returns an unsubscribe function. |
| `Sourcetify.getCurrentTrack()` | `() => { title: string; artist: string } \| null` | Reads the current track title and artist from `[data-testid="now-playing-widget-v2"]` (or `null` if nothing is loaded). |
| `Sourcetify.addPlayerWidget(id, el)` | `(id: string, el: HTMLElement) => HTMLElement \| null` | Idempotently mounts an element inside `[data-testid="now-playing-bar"]` without duplicates (replaces/skips if `data-sourcetify-widget={id}` already exists). |
| `Sourcetify.injectCss(id, css)` | `(id: string, css: string) => HTMLStyleElement` | Idempotently creates or updates `<style id="sourcetify-plugin-css-{id}">` in `document.head`. |
| `Sourcetify.showToast(text)` | `(text: string) => void` | Displays a non-blocking floating toast notification inside the Spotify window. |

---

## 6. Copy-Paste Plugin Examples

### Example A — Player Bar BPM / Hi-Res Pill (`addPlayerWidget` + `injectCss`)

```js
// @id hi-res-pill
// @name Hi-Res Audio Pill
// @version 1.0.0
// @author sourcetify-community
// @description Adds a crisp accent status pill to Spotify's Now Playing bar.

Sourcetify.injectCss(
  "hi-res-pill",
  `
  .sourcetify-hi-res-pill {
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.04em;
    padding: 3px 8px;
    border-radius: 999px;
    border: 1px solid rgba(127, 227, 196, 0.35);
    background: rgba(127, 227, 196, 0.12);
    color: #7fe3c4;
    margin-left: 8px;
    user-select: none;
  }
  `
);

Sourcetify.onDomChange(() => {
  const pill = document.createElement("span");
  pill.className = "sourcetify-hi-res-pill";
  pill.textContent = "120Hz · STUDIO";
  Sourcetify.addPlayerWidget("hi-res-pill", pill);
});
```

### Example B — Pure CSS Tweak (`style.css` + empty or minimal `index.js`)

```css
/* style.css */
[data-testid="main-view-container"] {
  letter-spacing: -0.005em;
}
```

> Tip: You can test and edit any plugin directly inside Sourcetify Studio via **Extensions -> + New Extension** (which includes starter templates and a built-in SDK Cheatsheet), then click **Apply Changes to Spotify** to hot-bundle it into `xpui.spa`.
