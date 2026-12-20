import { useEffect, useState } from "react";
import { AnimatePresence, motion } from "framer-motion";
import {
  ChevronDown,
  ChevronRight,
  Code2,
  FileCode2,
  Save,
  Sparkles,
  X,
} from "lucide-react";
import { SPRING_INSTANT, SPRING_MODAL } from "../motion/springs";
import type {
  SaveUserExtensionInput,
  UserExtensionInfo,
} from "../lib/tauri";

export type { SaveUserExtensionInput, UserExtensionInfo };

export interface UserExtensionModalProps {
  open: boolean;
  editingExtension: UserExtensionInfo | null;
  reducedMotion: boolean;
  isSaving: boolean;
  onClose: () => void;
  onSave: (input: SaveUserExtensionInput) => void | Promise<void>;
}

interface StarterTemplate {
  key: string;
  label: string;
  defaultId: string;
  defaultName: string;
  description: string;
  jsCode: string;
  cssCode: string;
}

const STARTER_TEMPLATES: readonly StarterTemplate[] = [
  {
    key: "blank",
    label: "Blank Plugin",
    defaultId: "my-custom-plugin",
    defaultName: "My Custom Plugin",
    description: "Minimal Sourcetify plugin skeleton using window.__sourcetifyApi.",
    jsCode: `// Runs safely inside (function(Sourcetify){ ... })
Sourcetify.onDomChange(() => {
  const track = Sourcetify.getCurrentTrack();
  if (track) {
    // React to track or DOM updates here
  }
});
`,
    cssCode: `/* Optional CSS injected alongside theme.css */\n`,
  },
  {
    key: "now-playing-toast",
    label: "Now-Playing Toast",
    defaultId: "now-playing-toast",
    defaultName: "Now-Playing Toast",
    description: "Shows a sleek floating toast inside Spotify whenever the track changes.",
    jsCode: `let lastTrackKey = "";

Sourcetify.onDomChange(() => {
  const track = Sourcetify.getCurrentTrack();
  if (!track || !track.title) return;
  const key = track.title + "::" + track.artist;
  if (key !== lastTrackKey) {
    lastTrackKey = key;
    Sourcetify.showToast("Now Playing: " + track.title + " — " + track.artist);
  }
});
`,
    cssCode: `/* Optional toast accent tweak */\n`,
  },
  {
    key: "player-bar-badge",
    label: "Player Bar Badge",
    defaultId: "player-bar-badge",
    defaultName: "Player Bar Badge",
    description: "Mounts a crisp 120Hz pill widget inside Spotify's bottom player bar.",
    jsCode: `Sourcetify.injectCss(
  "player-bar-badge-css",
  ".sourcetify-sdk-pill { padding: 3px 9px; border-radius: 999px; font-size: 11px; font-weight: 600; background: rgba(127,227,196,0.14); color: #7fe3c4; border: 1px solid rgba(127,227,196,0.35); margin-left: 8px; }"
);

Sourcetify.onDomChange(() => {
  const track = Sourcetify.getCurrentTrack();
  const label = track?.title ? "120Hz · " + track.title.slice(0, 18) : "120Hz SDK";
  const existing = document.querySelector('[data-sourcetify-widget-id="player-bar-badge"]');
  if (existing) {
    if (existing.textContent !== label) existing.textContent = label;
    return;
  }
  const el = document.createElement("span");
  el.className = "sourcetify-sdk-pill";
  el.textContent = label;
  Sourcetify.addPlayerWidget("player-bar-badge", el);
});
`,
    cssCode: `/* Widget styles are injected via Sourcetify.injectCss or here */\n`,
  },
  {
    key: "custom-css-tweak",
    label: "Custom CSS Tweak",
    defaultId: "custom-css-tweak",
    defaultName: "Custom CSS Tweak",
    description: "Pure CSS refinement for album cover corners and crisp track row highlights.",
    jsCode: `// Pure CSS plugin — optional JS notification on startup\nSourcetify.showToast("Custom CSS Tweak active");\n`,
    cssCode: `[data-testid="tracklist-row"]:hover {
  border-radius: 8px !important;
  background-color: rgba(127, 227, 196, 0.08) !important;
}

[data-testid="cover-art-image"] {
  border-radius: 10px !important;
}
`,
  },
];

const ID_REGEX = /^[a-z0-9][a-z0-9-]{0,46}[a-z0-9]$/;

function slugifyId(raw: string): string {
  return raw
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "")
    .slice(0, 48);
}

export function UserExtensionModal({
  open,
  editingExtension,
  reducedMotion,
  isSaving,
  onClose,
  onSave,
}: UserExtensionModalProps) {
  const isEditing = editingExtension !== null;

  const [id, setId] = useState("my-custom-plugin");
  const [idTouched, setIdTouched] = useState(false);
  const [name, setName] = useState("My Custom Plugin");
  const [version, setVersion] = useState("1.0.0");
  const [author, setAuthor] = useState("Community");
  const [description, setDescription] = useState(
    STARTER_TEMPLATES[0].description,
  );
  const [jsCode, setJsCode] = useState(STARTER_TEMPLATES[0].jsCode);
  const [cssCode, setCssCode] = useState(STARTER_TEMPLATES[0].cssCode);
  const [activeCodeTab, setActiveCodeTab] = useState<"js" | "css">("js");
  const [sdkOpen, setSdkOpen] = useState(false);

  useEffect(() => {
    if (!open) return;
    if (editingExtension) {
      setId(editingExtension.id);
      setIdTouched(true);
      setName(editingExtension.name);
      setVersion(editingExtension.version);
      setAuthor(editingExtension.author);
      setDescription(editingExtension.description);
      setJsCode(editingExtension.js_code);
      setCssCode(editingExtension.css_code);
    } else {
      const tpl = STARTER_TEMPLATES[0];
      setId(tpl.defaultId);
      setIdTouched(false);
      setName(tpl.defaultName);
      setVersion("1.0.0");
      setAuthor("Community");
      setDescription(tpl.description);
      setJsCode(tpl.jsCode);
      setCssCode(tpl.cssCode);
    }
    setActiveCodeTab("js");
  }, [open, editingExtension]);

  useEffect(() => {
    if (!open) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        onClose();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [open, onClose]);

  const idValid = ID_REGEX.test(id.trim());
  const canSubmit =
    idValid && name.trim().length > 0 && version.trim().length > 0 && !isSaving;

  const applyTemplate = (tpl: StarterTemplate) => {
    if (!isEditing) {
      setId(tpl.defaultId);
      setIdTouched(false);
      setName(tpl.defaultName);
    }
    setDescription(tpl.description);
    setJsCode(tpl.jsCode);
    setCssCode(tpl.cssCode);
  };

  const handleNameChange = (nextName: string) => {
    setName(nextName);
    if (!isEditing && !idTouched) {
      const slug = slugifyId(nextName);
      if (slug.length >= 2) {
        setId(slug);
      }
    }
  };

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    if (!canSubmit) return;
    void onSave({
      id: id.trim(),
      name: name.trim(),
      version: version.trim(),
      author: author.trim() || "Community",
      description: description.trim(),
      js_code: jsCode,
      css_code: cssCode,
    });
  };

  return (
    <AnimatePresence>
      {open && (
        <motion.div
          initial={reducedMotion ? false : { opacity: 0 }}
          animate={{ opacity: 1 }}
          exit={reducedMotion ? undefined : { opacity: 0 }}
          transition={reducedMotion ? SPRING_INSTANT : SPRING_MODAL}
          className="fixed inset-0 z-50 flex items-center justify-center p-4"
          style={{ backgroundColor: "rgba(0, 0, 0, 0.72)" }}
          onClick={onClose}
        >
          <motion.div
            initial={reducedMotion ? false : { opacity: 0, scale: 0.97, y: 12 }}
            animate={{ opacity: 1, scale: 1, y: 0 }}
            exit={reducedMotion ? undefined : { opacity: 0, scale: 0.97, y: 8 }}
            transition={reducedMotion ? SPRING_INSTANT : SPRING_MODAL}
            onClick={(e) => e.stopPropagation()}
            role="dialog"
            aria-modal="true"
            aria-label={
              isEditing ? "Edit Community Extension" : "New Community Extension"
            }
            className="flex max-h-[88vh] w-full max-w-3xl flex-col overflow-hidden rounded-2xl"
            style={{
              backgroundColor: "var(--surface)",
              border: "1px solid var(--line-strong)",
              boxShadow: "0 24px 64px rgba(0, 0, 0, 0.65)",
            }}
          >
            {/* Modal Header */}
            <div
              className="flex items-center justify-between px-5 py-4"
              style={{
                backgroundColor: "var(--panel)",
                borderBottom: "1px solid var(--line)",
              }}
            >
              <div className="flex items-center gap-2.5">
                <Code2 className="h-4.5 w-4.5" style={{ color: "var(--accent)" }} />
                <h2 className="font-brand text-base font-semibold text-fg">
                  {isEditing
                    ? `Edit Extension · ${editingExtension.name}`
                    : "Create Community Extension"}
                </h2>
              </div>
              <button
                type="button"
                onClick={onClose}
                aria-label="Close modal"
                className="cursor-pointer rounded-lg p-1.5 text-muted hover:text-fg"
                style={{ backgroundColor: "var(--raised)" }}
              >
                <X className="h-4 w-4" />
              </button>
            </div>

            {/* Scrollable Body */}
            <form
              onSubmit={handleSubmit}
              className="flex flex-1 flex-col gap-4 overflow-y-auto p-5"
            >
              {/* Starter Template Pills */}
              <div className="flex flex-col gap-2">
                <span className="text-[11px] font-medium text-muted">
                  Starter Templates
                </span>
                <div className="flex flex-wrap gap-2">
                  {STARTER_TEMPLATES.map((tpl) => (
                    <button
                      key={tpl.key}
                      type="button"
                      onClick={() => applyTemplate(tpl)}
                      className="inline-flex cursor-pointer items-center gap-1.5 rounded-full px-3 py-1 text-xs font-medium text-fg transition-colors hover:border-line-strong"
                      style={{
                        backgroundColor: "var(--raised)",
                        border: "1px solid var(--line)",
                      }}
                    >
                      <Sparkles
                        className="h-3 w-3"
                        style={{ color: "var(--accent)" }}
                      />
                      {tpl.label}
                    </button>
                  ))}
                </div>
              </div>

              {/* Metadata Grid */}
              <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
                <label className="flex flex-col gap-1 text-xs">
                  <span className="font-medium text-muted">Extension Name</span>
                  <input
                    type="text"
                    required
                    value={name}
                    onChange={(e) => handleNameChange(e.target.value)}
                    placeholder="My Custom Plugin"
                    className="rounded-lg px-3 py-2 text-xs text-fg placeholder:text-faint"
                    style={{
                      backgroundColor: "var(--panel)",
                      border: "1px solid var(--line-strong)",
                    }}
                  />
                </label>

                <label className="flex flex-col gap-1 text-xs">
                  <span className="flex items-center justify-between font-medium text-muted">
                    <span>Extension ID (kebab-case)</span>
                    {!idValid && (
                      <span className="text-[10px]" style={{ color: "var(--bad)" }}>
                        a-z, 0-9, dashes (2–48 chars)
                      </span>
                    )}
                  </span>
                  <input
                    type="text"
                    required
                    disabled={isEditing}
                    value={id}
                    onChange={(e) => {
                      setIdTouched(true);
                      setId(e.target.value.toLowerCase());
                    }}
                    placeholder="my-custom-plugin"
                    className="rounded-lg px-3 py-2 font-mono text-xs text-fg placeholder:text-faint disabled:opacity-60"
                    style={{
                      backgroundColor: "var(--panel)",
                      border: `1px solid ${
                        idValid ? "var(--line-strong)" : "var(--bad)"
                      }`,
                    }}
                  />
                </label>

                <label className="flex flex-col gap-1 text-xs">
                  <span className="font-medium text-muted">Version</span>
                  <input
                    type="text"
                    required
                    value={version}
                    onChange={(e) => setVersion(e.target.value)}
                    placeholder="1.0.0"
                    className="rounded-lg px-3 py-2 font-mono text-xs text-fg placeholder:text-faint"
                    style={{
                      backgroundColor: "var(--panel)",
                      border: "1px solid var(--line-strong)",
                    }}
                  />
                </label>

                <label className="flex flex-col gap-1 text-xs">
                  <span className="font-medium text-muted">Author</span>
                  <input
                    type="text"
                    value={author}
                    onChange={(e) => setAuthor(e.target.value)}
                    placeholder="Community"
                    className="rounded-lg px-3 py-2 text-xs text-fg placeholder:text-faint"
                    style={{
                      backgroundColor: "var(--panel)",
                      border: "1px solid var(--line-strong)",
                    }}
                  />
                </label>
              </div>

              <label className="flex flex-col gap-1 text-xs">
                <span className="font-medium text-muted">Description</span>
                <input
                  type="text"
                  value={description}
                  onChange={(e) => setDescription(e.target.value)}
                  placeholder="Short description of what this plugin does inside Spotify..."
                  className="rounded-lg px-3 py-2 text-xs text-fg placeholder:text-faint"
                  style={{
                    backgroundColor: "var(--panel)",
                    border: "1px solid var(--line-strong)",
                  }}
                />
              </label>

              {/* Collapsible SDK Cheatsheet */}
              <div
                className="rounded-xl"
                style={{
                  backgroundColor: "var(--panel)",
                  border: "1px solid var(--line)",
                }}
              >
                <button
                  type="button"
                  onClick={() => setSdkOpen((v) => !v)}
                  className="flex w-full cursor-pointer items-center justify-between px-3.5 py-2.5 text-left text-xs font-medium text-fg"
                >
                  <span className="flex items-center gap-2">
                    <FileCode2
                      className="h-3.5 w-3.5"
                      style={{ color: "var(--accent)" }}
                    />
                    SDK Cheatsheet (
                    <code className="font-mono text-[11px]">
                      window.__sourcetifyApi
                    </code>{" "}
                    / <code className="font-mono text-[11px]">Sourcetify</code>)
                  </span>
                  {sdkOpen ? (
                    <ChevronDown className="h-4 w-4 text-muted" />
                  ) : (
                    <ChevronRight className="h-4 w-4 text-muted" />
                  )}
                </button>

                {sdkOpen && (
                  <div
                    className="grid grid-cols-1 gap-2 px-3.5 pb-3.5 text-[11px] text-muted sm:grid-cols-2"
                    style={{ borderTop: "1px solid var(--line)" }}
                  >
                    <div className="pt-2">
                      <code className="font-mono text-fg">
                        Sourcetify.getCurrentTrack()
                      </code>
                      <p>Returns active {`{ title, artist }`} or null.</p>
                    </div>
                    <div className="pt-2">
                      <code className="font-mono text-fg">
                        Sourcetify.onDomChange(fn)
                      </code>
                      <p>Registers a debounced MutationObserver callback.</p>
                    </div>
                    <div>
                      <code className="font-mono text-fg">
                        Sourcetify.addPlayerWidget(id, el)
                      </code>
                      <p>Mounts a deduped DOM element inside now-playing-bar.</p>
                    </div>
                    <div>
                      <code className="font-mono text-fg">
                        Sourcetify.injectCss(id, css)
                      </code>
                      <p>Idempotently injects a &lt;style&gt; tag into &lt;head&gt;.</p>
                    </div>
                    <div className="sm:col-span-2">
                      <code className="font-mono text-fg">
                        Sourcetify.showToast(text)
                      </code>
                      <p>Displays a non-blocking floating toast inside Spotify.</p>
                    </div>
                  </div>
                )}
              </div>

              {/* Code Editors: index.js & style.css */}
              <div className="flex flex-col gap-2">
                <div className="flex items-center justify-between">
                  <div className="flex items-center gap-1.5">
                    <button
                      type="button"
                      onClick={() => setActiveCodeTab("js")}
                      className="cursor-pointer rounded-lg px-3 py-1 font-mono text-xs font-medium"
                      style={{
                        backgroundColor:
                          activeCodeTab === "js"
                            ? "var(--accent-soft)"
                            : "var(--panel)",
                        color:
                          activeCodeTab === "js"
                            ? "var(--accent)"
                            : "var(--muted)",
                        border: `1px solid ${
                          activeCodeTab === "js"
                            ? "var(--accent)"
                            : "var(--line)"
                        }`,
                      }}
                    >
                      index.js
                    </button>
                    <button
                      type="button"
                      onClick={() => setActiveCodeTab("css")}
                      className="cursor-pointer rounded-lg px-3 py-1 font-mono text-xs font-medium"
                      style={{
                        backgroundColor:
                          activeCodeTab === "css"
                            ? "var(--accent-soft)"
                            : "var(--panel)",
                        color:
                          activeCodeTab === "css"
                            ? "var(--accent)"
                            : "var(--muted)",
                        border: `1px solid ${
                          activeCodeTab === "css"
                            ? "var(--accent)"
                            : "var(--line)"
                        }`,
                      }}
                    >
                      style.css
                    </button>
                  </div>

                  <span className="font-mono text-[10px] text-faint">
                    {activeCodeTab === "js"
                      ? `${jsCode.length} chars`
                      : `${cssCode.length} chars`}
                  </span>
                </div>

                {activeCodeTab === "js" ? (
                  <textarea
                    value={jsCode}
                    onChange={(e) => setJsCode(e.target.value)}
                    rows={9}
                    spellCheck={false}
                    aria-label="Extension JavaScript code"
                    className="w-full rounded-xl p-3 font-mono text-xs leading-relaxed text-fg"
                    style={{
                      backgroundColor: "var(--canvas)",
                      border: "1px solid var(--line-strong)",
                    }}
                  />
                ) : (
                  <textarea
                    value={cssCode}
                    onChange={(e) => setCssCode(e.target.value)}
                    rows={9}
                    spellCheck={false}
                    aria-label="Extension CSS code"
                    className="w-full rounded-xl p-3 font-mono text-xs leading-relaxed text-fg"
                    style={{
                      backgroundColor: "var(--canvas)",
                      border: "1px solid var(--line-strong)",
                    }}
                  />
                )}
              </div>

              {/* Footer Actions */}
              <div
                className="flex items-center justify-end gap-2 pt-3"
                style={{ borderTop: "1px solid var(--line)" }}
              >
                <button
                  type="button"
                  onClick={onClose}
                  className="cursor-pointer rounded-xl px-4 py-2 text-xs font-medium text-muted hover:text-fg"
                  style={{
                    backgroundColor: "var(--raised)",
                    border: "1px solid var(--line)",
                  }}
                >
                  Cancel
                </button>
                <button
                  type="submit"
                  disabled={!canSubmit}
                  className="inline-flex cursor-pointer items-center gap-1.5 rounded-xl px-4 py-2 text-xs font-semibold disabled:cursor-not-allowed disabled:opacity-45"
                  style={{
                    backgroundColor: "var(--accent)",
                    color: "var(--on-accent)",
                  }}
                >
                  <Save className="h-3.5 w-3.5" />
                  {isSaving
                    ? "Saving..."
                    : isEditing
                      ? "Save Changes"
                      : "Save & Enable Extension"}
                </button>
              </div>
            </form>
          </motion.div>
        </motion.div>
      )}
    </AnimatePresence>
  );
}
