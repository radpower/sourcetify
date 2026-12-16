//! Zero-allocation, GPU-friendly 120Hz spring and motion engine.
//!
//! Tuned for `8.33 ms` (`120 Hz`) frames with `<= 1/240 s` sub-stepping for
//! unconditional stability across 60/120/144/240 Hz displays, `dt` clamping
//! (`<= 0.033 s`), `reduced_motion` instant snapping, and automatic settlement
//! so idle CPU/GPU usage drops to 0%.

use std::collections::HashMap;
use std::f32::consts::TAU;

use crate::tokens::Layout;

/// Maximum per-frame delta time (`33 ms`) to prevent spring explosions after stalls.
pub const MAX_FRAME_DT_SECS: f32 = 0.033;

/// Fixed maximum physics substep (`<= 1/240 s`) for unconditional spring stability.
pub const SUBSTEP_DT_SECS: f32 = 1.0 / 240.0;

/// Position tolerance for automatic spring settlement.
pub const VALUE_SETTLE_EPSILON: f32 = 0.002;

/// Velocity tolerance for automatic spring settlement.
pub const VELOCITY_SETTLE_EPSILON: f32 = 0.005;

const LAYOUT_STIFFNESS: f32 = 1200.0;
const LAYOUT_DAMPING: f32 = 70.0;

const OVERLAY_STIFFNESS: f32 = 1400.0;
const OVERLAY_DAMPING: f32 = 75.0;

const PULSE_STIFFNESS: f32 = 950.0;
const PULSE_DAMPING: f32 = 62.0;

/// Critically damped second-order spring evaluated with semi-implicit Euler sub-stepping.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spring {
    pub value: f32,
    pub target: f32,
    pub velocity: f32,
    pub stiffness: f32,
    pub damping: f32,
}

impl Spring {
    /// Creates a spring already settled at `v` with zero velocity.
    #[must_use]
    pub const fn new_settled(v: f32, stiffness: f32, damping: f32) -> Self {
        Self {
            value: v,
            target: v,
            velocity: 0.0,
            stiffness,
            damping,
        }
    }

    /// Updates the target position without resetting current position or velocity.
    #[inline]
    pub fn set_target(&mut self, target: f32) {
        self.target = target;
    }

    /// Immediately snaps `value` and `target` to `value` with zero velocity.
    #[inline]
    pub fn snap(&mut self, value: f32) {
        self.value = value;
        self.target = value;
        self.velocity = 0.0;
    }

    /// Advances the spring by `dt_secs` (clamped to `<= 0.033 s`), sub-stepping at `<= 1/240 s`.
    ///
    /// When `reduced_motion` is `true`, the spring immediately snaps to `target`.
    pub fn step(&mut self, dt_secs: f32, reduced_motion: bool) {
        if reduced_motion {
            self.snap(self.target);
            return;
        }

        if self.is_settled() {
            self.value = self.target;
            self.velocity = 0.0;
            return;
        }

        if !dt_secs.is_finite() || dt_secs <= 0.0 {
            return;
        }

        let dt = dt_secs.min(MAX_FRAME_DT_SECS);
        let substeps = (dt / SUBSTEP_DT_SECS).ceil().max(1.0) as u32;
        let sub_dt = dt / (substeps as f32);

        for _ in 0..substeps {
            let displacement = self.value - self.target;
            let accel = -self.stiffness * displacement - self.damping * self.velocity;
            self.velocity += accel * sub_dt;
            self.value += self.velocity * sub_dt;
        }

        if self.is_settled() {
            self.value = self.target;
            self.velocity = 0.0;
        }
    }

    /// Returns `true` when position and velocity are within settlement epsilons.
    #[inline]
    #[must_use]
    pub fn is_settled(&self) -> bool {
        (self.value - self.target).abs() <= VALUE_SETTLE_EPSILON
            && self.velocity.abs() <= VELOCITY_SETTLE_EPSILON
    }
}

/// Centralized 120Hz animation state for shell layout, modals, routes, toasts, and playback.
#[derive(Debug, Clone)]
pub struct UiAnimations {
    pub sidebar_width: Spring,
    pub right_drawer_width: Spring,
    pub modal_progress: Spring,
    pub view_transition: Spring,
    pub play_pulse: Spring,
    pub toast_progress: HashMap<u64, Spring>,
    pub ambient_phase: f32,
}

impl Default for UiAnimations {
    fn default() -> Self {
        Self {
            sidebar_width: Spring::new_settled(
                Layout::SIDEBAR_WIDTH_EXPANDED,
                LAYOUT_STIFFNESS,
                LAYOUT_DAMPING,
            ),
            right_drawer_width: Spring::new_settled(0.0, LAYOUT_STIFFNESS, LAYOUT_DAMPING),
            modal_progress: Spring::new_settled(0.0, OVERLAY_STIFFNESS, OVERLAY_DAMPING),
            view_transition: Spring::new_settled(1.0, OVERLAY_STIFFNESS, OVERLAY_DAMPING),
            play_pulse: Spring::new_settled(0.0, PULSE_STIFFNESS, PULSE_DAMPING),
            toast_progress: HashMap::new(),
            ambient_phase: 0.0,
        }
    }
}

impl UiAnimations {
    /// Creates a settled [`UiAnimations`] instance matching [`Default`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Advances all active springs and the ambient playback phase for one frame.
    pub fn tick(&mut self, dt_secs: f32, is_playing: bool, reduced_motion: bool) {
        let dt = if dt_secs.is_finite() {
            dt_secs.clamp(0.0, MAX_FRAME_DT_SECS)
        } else {
            0.0
        };

        self.sidebar_width.step(dt, reduced_motion);
        self.right_drawer_width.step(dt, reduced_motion);
        self.modal_progress.step(dt, reduced_motion);
        self.view_transition.step(dt, reduced_motion);
        self.play_pulse.step(dt, reduced_motion);

        for spring in self.toast_progress.values_mut() {
            spring.step(dt, reduced_motion);
        }

        if is_playing && !reduced_motion && dt > 0.0 {
            self.ambient_phase = (self.ambient_phase + TAU * dt).rem_euclid(TAU);
        }
    }

    /// Returns `true` only while playback or at least one spring still needs frame ticks.
    #[must_use]
    pub fn is_animating(&self, is_playing: bool) -> bool {
        is_playing
            || !self.sidebar_width.is_settled()
            || !self.right_drawer_width.is_settled()
            || !self.modal_progress.is_settled()
            || !self.view_transition.is_settled()
            || !self.play_pulse.is_settled()
            || self.toast_progress.values().any(|s| !s.is_settled())
    }

    /// Animates the left sidebar between `260.0` (expanded) and `72.0` (collapsed).
    pub fn on_sidebar_toggle(&mut self, collapsed: bool) {
        let target = if collapsed {
            Layout::SIDEBAR_WIDTH_COLLAPSED
        } else {
            Layout::SIDEBAR_WIDTH_EXPANDED
        };
        self.sidebar_width.set_target(target);
    }

    /// Animates the right drawer between `0.0` (closed) and `320.0` (open).
    pub fn on_right_drawer_toggle(&mut self, open: bool) {
        let target = if open {
            Layout::RIGHT_DRAWER_WIDTH
        } else {
            0.0
        };
        self.right_drawer_width.set_target(target);
    }

    /// Animates modal entrance/exit progress (`0.0 <-> 1.0`).
    pub fn on_modal_changed(&mut self, open: bool) {
        self.modal_progress.set_target(if open { 1.0 } else { 0.0 });
    }

    /// Triggers a `0.0 -> 1.0` route transition on navigation.
    pub fn on_route_changed(&mut self) {
        self.view_transition.snap(0.0);
        self.view_transition.set_target(1.0);
    }

    /// Fires a tactile `1.0 -> 0.0` impulse on play/pause toggle.
    pub fn trigger_play_pulse(&mut self) {
        self.play_pulse.snap(1.0);
        self.play_pulse.set_target(0.0);
    }

    /// Registers a newly spawned toast for a `0.0 -> 1.0` slide-in transition.
    pub fn register_toast(&mut self, id: u64) {
        let entry = self
            .toast_progress
            .entry(id)
            .or_insert_with(|| Spring::new_settled(0.0, OVERLAY_STIFFNESS, OVERLAY_DAMPING));
        entry.set_target(1.0);
    }

    /// Removes a dismissed toast's spring state.
    pub fn remove_toast(&mut self, id: u64) {
        self.toast_progress.remove(&id);
    }

    /// Returns the normalized `0.0..=1.0` slide-in factor for toast `id`.
    #[must_use]
    pub fn toast_factor(&self, id: u64) -> f32 {
        self.toast_progress
            .get(&id)
            .map_or(1.0, |s| s.value.clamp(0.0, 1.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::PI;

    #[test]
    fn spring_new_settled_starts_settled_and_step_is_noop() {
        let mut spring = Spring::new_settled(42.0, 1200.0, 70.0);
        assert!(spring.is_settled());
        assert_eq!(spring.value, 42.0);
        assert_eq!(spring.target, 42.0);
        assert_eq!(spring.velocity, 0.0);

        spring.step(1.0 / 120.0, false);
        assert!(spring.is_settled());
        assert_eq!(spring.value, 42.0);
        assert_eq!(spring.velocity, 0.0);
    }

    #[test]
    fn spring_converges_and_auto_settles_across_refresh_rates() {
        for dt in [1.0_f32 / 60.0, 1.0 / 120.0, 1.0 / 144.0, 1.0 / 240.0] {
            let mut spring = Spring::new_settled(260.0, LAYOUT_STIFFNESS, LAYOUT_DAMPING);
            spring.set_target(72.0);
            assert!(!spring.is_settled());

            let steps = (0.8_f32 / dt).ceil() as usize;
            for _ in 0..steps {
                spring.step(dt, false);
            }

            assert!(spring.is_settled(), "failed to settle at dt={dt}");
            assert_eq!(spring.value, 72.0);
            assert_eq!(spring.velocity, 0.0);
        }
    }

    #[test]
    fn spring_clamps_dt_and_ignores_invalid_deltas() {
        let mut clamped = Spring::new_settled(0.0, OVERLAY_STIFFNESS, OVERLAY_DAMPING);
        clamped.set_target(1.0);
        clamped.step(5.0, false);

        let mut reference = Spring::new_settled(0.0, OVERLAY_STIFFNESS, OVERLAY_DAMPING);
        reference.set_target(1.0);
        reference.step(MAX_FRAME_DT_SECS, false);

        assert_eq!(clamped.value, reference.value);
        assert_eq!(clamped.velocity, reference.velocity);

        let before = clamped;
        clamped.step(-0.1, false);
        assert_eq!(clamped, before);
        clamped.step(f32::NAN, false);
        assert_eq!(clamped, before);
        clamped.step(f32::INFINITY, false);
        assert_eq!(clamped, before);
    }

    #[test]
    fn spring_reduced_motion_snaps_immediately() {
        let mut spring = Spring::new_settled(0.0, OVERLAY_STIFFNESS, OVERLAY_DAMPING);
        spring.set_target(1.0);
        assert!(!spring.is_settled());

        spring.step(0.0, true);
        assert!(spring.is_settled());
        assert_eq!(spring.value, 1.0);
        assert_eq!(spring.velocity, 0.0);
    }

    #[test]
    fn ui_animations_default_is_settled_and_idle() {
        let anim = UiAnimations::new();
        assert_eq!(anim.sidebar_width, UiAnimations::default().sidebar_width);
        assert_eq!(anim.sidebar_width.value, 260.0);
        assert_eq!(anim.right_drawer_width.value, 0.0);
        assert_eq!(anim.modal_progress.value, 0.0);
        assert_eq!(anim.view_transition.value, 1.0);
        assert_eq!(anim.play_pulse.value, 0.0);
        assert_eq!(anim.ambient_phase, 0.0);
        assert!(!anim.is_animating(false));
        assert!(anim.is_animating(true));
    }

    #[test]
    fn ui_animations_transitions_converge_and_drop_to_zero_idle_cost() {
        let mut anim = UiAnimations::default();
        anim.on_sidebar_toggle(true);
        anim.on_right_drawer_toggle(true);
        anim.on_modal_changed(true);
        anim.on_route_changed();
        anim.trigger_play_pulse();

        assert!(anim.is_animating(false));
        assert_eq!(anim.view_transition.value, 0.0);
        assert_eq!(anim.play_pulse.value, 1.0);

        for _ in 0..96 {
            anim.tick(1.0 / 120.0, false, false);
        }

        assert!(!anim.is_animating(false));
        assert_eq!(anim.sidebar_width.value, 72.0);
        assert_eq!(anim.right_drawer_width.value, 320.0);
        assert_eq!(anim.modal_progress.value, 1.0);
        assert_eq!(anim.view_transition.value, 1.0);
        assert_eq!(anim.play_pulse.value, 0.0);
    }

    #[test]
    fn ui_animations_ambient_phase_advances_and_wraps() {
        let mut anim = UiAnimations::default();
        let dt = 0.01;

        anim.tick(dt, true, false);
        assert!((anim.ambient_phase - 2.0 * PI * dt).abs() < 1e-5);

        let paused_phase = anim.ambient_phase;
        anim.tick(dt, false, false);
        assert_eq!(anim.ambient_phase, paused_phase);

        anim.tick(dt, true, true);
        assert_eq!(anim.ambient_phase, paused_phase);

        // Wrap safely across multiple seconds using clamped 33ms steps.
        for _ in 0..200 {
            anim.tick(0.033, true, false);
            assert!((0.0..TAU).contains(&anim.ambient_phase));
        }
    }

    #[test]
    fn ui_animations_toast_lifecycle() {
        let mut anim = UiAnimations::default();
        assert_eq!(anim.toast_factor(99), 1.0);

        anim.register_toast(1);
        assert!(anim.is_animating(false));
        assert_eq!(anim.toast_factor(1), 0.0);

        for _ in 0..72 {
            anim.tick(1.0 / 120.0, false, false);
        }

        assert!((anim.toast_factor(1) - 1.0).abs() <= VALUE_SETTLE_EPSILON);
        assert!(!anim.is_animating(false));

        anim.remove_toast(1);
        assert!(!anim.toast_progress.contains_key(&1));
        assert_eq!(anim.toast_factor(1), 1.0);
    }

    #[test]
    fn ui_animations_reduced_motion_snaps_all_springs_in_one_tick() {
        let mut anim = UiAnimations::default();
        anim.on_sidebar_toggle(true);
        anim.on_right_drawer_toggle(true);
        anim.on_modal_changed(true);
        anim.on_route_changed();
        anim.trigger_play_pulse();
        anim.register_toast(7);

        assert!(anim.is_animating(false));

        anim.tick(1.0 / 120.0, false, true);

        assert!(!anim.is_animating(false));
        assert_eq!(anim.sidebar_width.value, 72.0);
        assert_eq!(anim.right_drawer_width.value, 320.0);
        assert_eq!(anim.modal_progress.value, 1.0);
        assert_eq!(anim.view_transition.value, 1.0);
        assert_eq!(anim.play_pulse.value, 0.0);
        assert_eq!(anim.toast_factor(7), 1.0);
    }
}
