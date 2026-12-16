import type { Transition, Variants } from "framer-motion";

export type MotionProfileId = "snappy-120hz" | "silky-spring" | "instant";

export interface MotionProfileMeta {
  id: MotionProfileId;
  name: string;
  badge: string;
  durationLabel: string;
  description: string;
  easingLabel: string;
  stiffness: number;
  damping: number;
  mass: number;
}

export const MOTION_PROFILES: readonly MotionProfileMeta[] = [
  {
    id: "snappy-120hz",
    name: "Snappy 120Hz",
    badge: "Default",
    durationLabel: "140 ms",
    description:
      "Crisp critically damped response tuned for 8.33 ms frames and zero overshoot on track rows and nav pills.",
    easingLabel: "cubic-bezier(0.22, 1, 0.36, 1)",
    stiffness: 520,
    damping: 36,
    mass: 0.75,
  },
  {
    id: "silky-spring",
    name: "Silky Spring",
    badge: "Fluid",
    durationLabel: "180 ms",
    description:
      "Slightly softer arrival for drawers, modals, and hover elevation with ultra-smooth deceleration.",
    easingLabel: "cubic-bezier(0.16, 1, 0.3, 1)",
    stiffness: 360,
    damping: 32,
    mass: 0.9,
  },
  {
    id: "instant",
    name: "Instant (0 ms)",
    badge: "Zero Latency",
    durationLabel: "0 ms",
    description:
      "Eliminates CSS transitions inside Spotify and minimizes motion in Studio for maximum input responsiveness.",
    easingLabel: "step-end",
    stiffness: 1000,
    damping: 80,
    mass: 0.5,
  },
] as const;

/**
 * GPU-composited spring configurations animating strictly `transform` & `opacity`.
 */
export const SPRING_SNAPPY: Transition = {
  type: "spring",
  stiffness: 520,
  damping: 36,
  mass: 0.75,
};

export const SPRING_SILKY: Transition = {
  type: "spring",
  stiffness: 360,
  damping: 32,
  mass: 0.9,
};

export const SPRING_MODAL: Transition = {
  type: "spring",
  stiffness: 460,
  damping: 34,
  mass: 0.85,
};

export const SPRING_INSTANT: Transition = {
  duration: 0.01,
};

export const PAGE_VARIANTS: Variants = {
  initial: {
    opacity: 0,
    y: 10,
    scale: 0.995,
  },
  animate: {
    opacity: 1,
    y: 0,
    scale: 1,
    transition: SPRING_SILKY,
  },
  exit: {
    opacity: 0,
    y: -6,
    scale: 0.995,
    transition: {
      duration: 0.12,
      ease: [0.22, 1, 0.36, 1],
    },
  },
};

export const BENTO_STAGGER: Variants = {
  initial: {},
  animate: {
    transition: {
      staggerChildren: 0.035,
      delayChildren: 0.02,
    },
  },
  exit: {
    transition: {
      staggerChildren: 0.015,
      staggerDirection: -1,
    },
  },
};

export const BENTO_ITEM: Variants = {
  initial: {
    opacity: 0,
    y: 12,
    scale: 0.985,
  },
  animate: {
    opacity: 1,
    y: 0,
    scale: 1,
    transition: SPRING_SNAPPY,
  },
  exit: {
    opacity: 0,
    y: -6,
    scale: 0.985,
    transition: {
      duration: 0.1,
    },
  },
};

/**
 * Resolves the active Framer Motion transition for a motion profile & reduced-motion state.
 */
export function resolveMotionTransition(
  profile: string,
  reducedMotion = false,
): Transition {
  if (reducedMotion || profile === "instant") {
    return SPRING_INSTANT;
  }
  if (profile === "silky-spring") {
    return SPRING_SILKY;
  }
  return SPRING_SNAPPY;
}
