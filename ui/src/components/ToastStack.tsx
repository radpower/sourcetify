import { AnimatePresence, motion } from "framer-motion";
import {
  AlertCircle,
  AlertTriangle,
  CheckCircle2,
  Info,
  X,
} from "lucide-react";
import type { ToastItem, ToastLevel } from "../lib/tauri";
import { SPRING_INSTANT, SPRING_SNAPPY } from "../motion/springs";

export interface ToastStackProps {
  toasts: readonly ToastItem[];
  reducedMotion: boolean;
  onDismiss: (id: number) => void;
}

function levelVisuals(level: ToastLevel): {
  accent: string;
  wash: string;
  Icon: typeof Info;
} {
  switch (level) {
    case "success":
      return {
        accent: "var(--good)",
        wash: "var(--good-soft)",
        Icon: CheckCircle2,
      };
    case "warning":
      return {
        accent: "var(--warn)",
        wash: "var(--warn-soft)",
        Icon: AlertTriangle,
      };
    case "error":
      return {
        accent: "var(--bad)",
        wash: "var(--bad-soft)",
        Icon: AlertCircle,
      };
    case "info":
    default:
      return {
        accent: "var(--accent)",
        wash: "var(--accent-soft)",
        Icon: Info,
      };
  }
}

export function ToastStack({
  toasts,
  reducedMotion,
  onDismiss,
}: ToastStackProps) {
  const transition = reducedMotion ? SPRING_INSTANT : SPRING_SNAPPY;

  return (
    <div
      aria-live="polite"
      className="pointer-events-none fixed right-4 bottom-4 z-50 flex w-[360px] max-w-[calc(100vw-2rem)] flex-col gap-2.5"
    >
      <AnimatePresence initial={false} mode="popLayout">
        {toasts.map((toast) => {
          const { accent, wash, Icon } = levelVisuals(toast.level);
          return (
            <motion.div
              key={toast.id}
              layout={!reducedMotion}
              initial={
                reducedMotion
                  ? { opacity: 1 }
                  : { opacity: 0, x: 24, scale: 0.96 }
              }
              animate={{ opacity: 1, x: 0, scale: 1 }}
              exit={
                reducedMotion
                  ? { opacity: 0 }
                  : { opacity: 0, x: 24, scale: 0.96 }
              }
              transition={transition}
              role="status"
              className="pointer-events-auto relative flex items-start gap-3 overflow-hidden rounded-xl p-3.5"
              style={{
                backgroundColor: "var(--surface)",
                border: "1px solid var(--line-strong)",
                boxShadow: "0 12px 32px rgba(0, 0, 0, 0.45)",
              }}
            >
              {/* Left 3px semantic bar */}
              <span
                aria-hidden="true"
                className="absolute top-0 bottom-0 left-0 w-[3px]"
                style={{ backgroundColor: accent }}
              />

              <div
                className="mt-0.5 flex h-7 w-7 shrink-0 items-center justify-center rounded-lg"
                style={{ backgroundColor: wash }}
              >
                <Icon className="h-4 w-4" style={{ color: accent }} />
              </div>

              <div className="min-w-0 flex-1">
                <div
                  className="text-xs font-semibold"
                  style={{ color: "var(--fg)" }}
                >
                  {toast.title}
                </div>
                <div
                  className="mt-0.5 text-xs leading-relaxed break-words"
                  style={{ color: "var(--muted)" }}
                >
                  {toast.message}
                </div>
              </div>

              <button
                type="button"
                aria-label={`Dismiss ${toast.title}`}
                onClick={() => onDismiss(toast.id)}
                className="shrink-0 cursor-pointer rounded-md p-1 transition-colors hover:opacity-80"
                style={{ color: "var(--faint)" }}
              >
                <X className="h-3.5 w-3.5" />
              </button>
            </motion.div>
          );
        })}
      </AnimatePresence>
    </div>
  );
}
