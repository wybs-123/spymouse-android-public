//! Display-only coupling to the original two left HUD elements.
pub fn visible(
    current: [[f32; 2]; 2],
    expanded: [[f32; 2]; 2],
    timers: [i32; 2],
    alpha: f32,
) -> bool {
    alpha.is_finite()
        && alpha > 0.01
        && timers.iter().all(|&t| t >= 0)
        && current
            .iter()
            .flatten()
            .zip(expanded.iter().flatten())
            .all(|(&a, &b)| a.is_finite() && b.is_finite() && (a - b).abs() <= 1.0)
}

#[cfg(test)]
mod tests {
    use super::visible;
    const OPEN: [[f32; 2]; 2] = [[10.0, 20.0], [180.0, 20.0]];
    #[test]
    fn normal_hud_is_visible() {
        assert!(visible(OPEN, OPEN, [0, 0], 1.0));
    }
    #[test]
    fn retract_request_hides_before_movement() {
        assert!(!visible(OPEN, OPEN, [-200, 0], 1.0));
    }
    #[test]
    fn hidden_or_mid_animation_stays_hidden() {
        assert!(!visible([[10.0, -80.0], [180.0, 20.0]], OPEN, [0, 0], 1.0));
        assert!(!visible([[10.0, 10.0], [180.0, 20.0]], OPEN, [100, 0], 1.0));
    }
    #[test]
    fn restoring_original_position_restores_layer() {
        assert!(visible(OPEN, OPEN, [1, 1], 1.0));
    }
    #[test]
    fn invalid_or_transparent_hud_hides() {
        assert!(!visible(OPEN, OPEN, [0, 0], 0.0));
        assert!(!visible(OPEN, OPEN, [0, 0], f32::NAN));
        assert!(!visible([[f32::NAN, 20.0], OPEN[1]], OPEN, [0, 0], 1.0));
    }
}
