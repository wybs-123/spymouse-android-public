//! Pure diagnostics policy. Never selects or changes a rendering path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    Forced, NoWindow, Size, Origin, Anchor, Position, Hidden, Opacity,
    Transform, NotOpaque, NotEagl, Eligible,
}

pub fn geometry_reason(failed: [bool; 7]) -> Option<Reason> {
    let reasons = [Reason::Size, Reason::Origin, Reason::Anchor, Reason::Position,
        Reason::Hidden, Reason::Opacity, Reason::Transform];
    failed.iter().position(|&v| v).map(|i| reasons[i])
}

/// Bound diagnostics by unique (layer, depth, reason), not by frame count.
#[derive(Default)]
pub struct ReportBudget { seen: Vec<(u32, usize, Reason)> }
impl ReportBudget {
    pub fn admit(&mut self, enabled: bool, layer: u32, depth: usize, reason: Reason) -> bool {
        if !enabled || self.seen.len() >= 32 { return false; }
        let key = (layer, depth, reason);
        if self.seen.contains(&key) { return false; }
        self.seen.push(key);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_existing_geometry_priority() {
        let reasons = [Reason::Size, Reason::Origin, Reason::Anchor, Reason::Position,
            Reason::Hidden, Reason::Opacity, Reason::Transform];
        assert_eq!(geometry_reason([false; 7]), None);
        for i in 0..7 {
            let mut failed = [false; 7];
            failed[i..].fill(true);
            assert_eq!(geometry_reason(failed), Some(reasons[i]));
        }
    }
    #[test]
    fn all_128_geometry_combinations_preserve_old_decision() {
        for mask in 0..128u32 {
            let failed = std::array::from_fn(|i| mask & (1 << i) != 0);
            let old_reject = failed[0] || failed[1] || failed[2] || failed[3]
                || failed[4] || failed[5] || failed[6];
            assert_eq!(geometry_reason(failed).is_some(), old_reject);
        }
    }
    #[test]
    fn disabled_does_not_consume_budget() {
        let mut b = ReportBudget::default();
        for id in 0..100 { assert!(!b.admit(false, id, 0, Reason::Size)); }
        assert!(b.seen.is_empty());
        assert!(b.admit(true, 1, 0, Reason::Size));
    }
    #[test]
    fn repeat_frames_do_not_log_again() {
        let mut b = ReportBudget::default();
        assert!(b.admit(true, 1, 0, Reason::Size));
        for _ in 0..10000 { assert!(!b.admit(true, 1, 0, Reason::Size)); }
        assert!(b.admit(true, 1, 0, Reason::Eligible));
        assert!(b.admit(true, 1, 1, Reason::Size));
    }
    #[test]
    fn changing_layers_cannot_grow_without_bound() {
        let mut b = ReportBudget::default();
        for id in 0..1000 { assert_eq!(b.admit(true, id, 0, Reason::Position), id < 32); }
        assert_eq!(b.seen.len(), 32);
    }
}
