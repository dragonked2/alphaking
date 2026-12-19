//! Frame-time controller for Enhanced. It never touches simulation, HUD
//! resolution, saved settings, or texture/geometry quality. The few discrete
//! steps prevent per-frame allocations and make performance reproducible.
const TIERS: [u32; 4] = [100, 85, 70, 60];
const PIXEL_LIMIT: f64 = 2_600_000.;

pub struct Adaptive {
    tier: usize,
    cooldown: f32,
    settle: u8,
    slow: f32,
    fast: f32,
    pub changes: u32,
}

impl Default for Adaptive {
    fn default() -> Self {
        Self {
            tier: 1,
            cooldown: 0.,
            settle: 10,
            slow: 0.,
            fast: 0.,
            changes: 0,
        }
    }
}

impl Adaptive {
    pub fn observe(&mut self, seconds: f32) {
        if !seconds.is_finite() || seconds <= 0. {
            return;
        }
        if self.settle != 0 {
            self.settle -= 1;
            return;
        }
        // Debugger stops, alt-tab and a single terrain load cannot cause an
        // instant downgrade. Only consecutive normal frame pressure counts.
        if seconds > 1.0 {
            self.fast = 0.;
            self.slow = 0.;
            return;
        }
        let span = seconds.min(0.055);
        self.cooldown = (self.cooldown - span).max(0.);
        if seconds > 0.022 {
            self.slow += span;
            self.fast = 0.;
        } else {
            self.slow = (self.slow - 2. * span).max(0.);
            // Require spare time, not just a 60 Hz vsync cap. At that cap
            // the controller holds its current step rather than hunting.
            if seconds < 0.0160 {
                self.fast += span;
            } else {
                self.fast = 0.;
            }
        }
        let changed = if self.slow >= 0.53 && self.tier + 1 < TIERS.len() {
            self.tier += 1;
            self.cooldown = 9.;
            true
        } else if self.fast >= 5. && self.cooldown == 0. && self.tier > 0 {
            self.tier -= 1;
            self.cooldown = 5.;
            true
        } else {
            false
        };
        if changed {
            self.fast = 0.;
            self.slow = 0.;
            self.settle = 5;
            self.changes = self.changes.saturating_add(1);
        }
    }

    pub fn percent(&self) -> u32 {
        TIERS[self.tier]
    }

    pub fn size(&self, width: u32, height: u32) -> Option<(u32, u32)> {
        if width < 800 || height < 480 {
            return None;
        }
        let cap = (PIXEL_LIMIT / (f64::from(width) * f64::from(height))).sqrt();
        let scale = (f64::from(self.percent()) / 100.).min(cap);
        let dim = |value| ((f64::from(value) * scale).floor() as u32).max(16) & !1;
        Some((dim(width), dim(height)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sustained_load_reduces_scale_without_reallocating_each_frame() {
        let mut q = Adaptive::default();
        for _ in 0..150 {
            q.observe(0.039);
        }
        assert_eq!(q.percent(), 60);
        assert_eq!(q.changes, 2);
        assert_eq!(q.size(1280, 720), Some((768, 432)));
    }

    #[test]
    fn occasional_hitch_and_bad_clock_do_not_change_the_tier() {
        let mut q = Adaptive::default();
        for _ in 0..30 {
            for _ in 0..9 {
                q.observe(1. / 60.);
            }
            q.observe(0.12);
            q.observe(f32::NAN);
        }
        assert_eq!(q.percent(), 85);
        assert_eq!(q.changes, 0);
        assert_eq!(q.size(640, 360), None);
    }

    #[test]
    fn quality_recovers_only_with_headroom_and_never_overallocates_at_4k() {
        let mut q = Adaptive::default();
        for _ in 0..100 {
            q.observe(0.057);
        }
        for _ in 0..400 {
            q.observe(0.016_667);
        }
        assert_eq!(q.percent(), 60);
        for _ in 0..2000 {
            q.observe(0.012);
        }
        assert_eq!(q.percent(), 100);
        let (w, h) = q.size(3840, 2160).unwrap();
        assert!(w * h <= PIXEL_LIMIT as u32);
        assert!((w as f32 / h as f32 - 16. / 9.).abs() < 0.007);
    }
}
