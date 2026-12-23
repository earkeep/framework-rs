//! Material 3 Expressive moves with springs.
//!
//! A transition of the framework takes a Bézier curve, so styles use the curves that Material
//! gives for each spring: in `css!` as `transition: transform 350ms cubic-bezier(…)`. What is
//! drawn by hand, such as the loading indicator, follows the spring itself with [`Spring`].
//!
//! | spring | curve | time |
//! | --- | --- | --- |
//! | fast spatial | `0.42, 1.67, 0.21, 0.90` | 350ms |
//! | default spatial | `0.38, 1.21, 0.22, 1.00` | 500ms |
//! | slow spatial | `0.39, 1.29, 0.35, 0.98` | 650ms |
//! | fast effects | `0.31, 0.94, 0.34, 1.00` | 150ms |
//! | default effects | `0.34, 0.80, 0.34, 1.00` | 200ms |
//! | slow effects | `0.34, 0.88, 0.34, 1.00` | 300ms |

/// A damped spring, as Compose Material 3 describes one. The numbers are its `MotionTokens` of
/// the expressive scheme.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring {
    /// Below 1 it goes past its end and comes back.
    pub damping: f32,
    pub stiffness: f32,
}

impl Spring {
    pub const FAST_SPATIAL: Spring = Spring { damping: 0.6, stiffness: 800.0 };
    pub const DEFAULT_SPATIAL: Spring = Spring { damping: 0.8, stiffness: 380.0 };
    pub const SLOW_SPATIAL: Spring = Spring { damping: 0.8, stiffness: 200.0 };
    pub const FAST_EFFECTS: Spring = Spring { damping: 1.0, stiffness: 3800.0 };
    pub const DEFAULT_EFFECTS: Spring = Spring { damping: 1.0, stiffness: 1600.0 };
    pub const SLOW_EFFECTS: Spring = Spring { damping: 1.0, stiffness: 800.0 };

    /// How far from 0 to 1 it is after so many seconds.
    pub fn at(self, seconds: f32) -> f32 {
        let (t, natural) = (seconds.max(0.0), self.stiffness.sqrt());
        let left = if self.damping < 1.0 {
            let damped = natural * (1.0 - self.damping * self.damping).sqrt();
            (-self.damping * natural * t).exp()
                * ((damped * t).cos() + self.damping * natural / damped * (damped * t).sin())
        } else {
            (-natural * t).exp() * (1.0 + natural * t)
        };
        1.0 - left
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spatial_spring_overshoots_and_an_effects_one_does_not() {
        let most = |s: Spring| (0..2000).map(|ms| s.at(ms as f32 / 1000.0)).fold(0.0, f32::max);
        assert!(most(Spring::FAST_SPATIAL) > 1.05);
        assert!(most(Spring::DEFAULT_EFFECTS) <= 1.0);
        assert!((Spring::SLOW_SPATIAL.at(2.0) - 1.0).abs() < 0.001);
        assert_eq!(Spring::FAST_EFFECTS.at(0.0), 0.0);
    }
}
