/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! Current-run goal display state. No historical achievement flags are accepted.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Condition {
    pub kind: i32,
    pub threshold: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Goal {
    pub first: Condition,
    pub second: Option<Condition>,
}

#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub elapsed_ms: Option<i32>,
    pub score: Option<i32>,
    pub won: bool,
    pub disqualified: bool,
    pub metrics: [Option<i32>; 30],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayState {
    Pending,
    Failed,
    Achieved,
}

/// Only these counters have enough evidence to treat a violated condition as a
/// live failure. Other comparisons remain useful at the actual end of the run.
pub fn supported_failure_kind(kind: i32) -> bool {
    matches!(kind, 8 | 9 | 11)
}

fn condition_satisfied(condition: Condition, snapshot: &Snapshot) -> Option<bool> {
    let Condition { kind, threshold } = condition;
    if threshold < 0 && kind != 13 {
        return None;
    }
    let value = match kind {
        0 => snapshot.score,
        8 => snapshot.elapsed_ms,
        1..=7 | 9..=14 | 16..=29 => snapshot.metrics[kind as usize],
        // The all-crumbs rule reads scene/map state, not a supported metric.
        // An absent or unrecognized goal is not evidence of failure.
        _ => None,
    }?;
    if value < 0 {
        return None;
    }
    Some(match kind {
        0..=7 | 12 | 14 => value >= threshold,
        // Preserve the original integer division: 60.999 seconds is still 60.
        8 => value / 1000 <= threshold,
        13 => value == 0,
        _ => value <= threshold,
    })
}

pub fn evaluate(goal: Goal, snapshot: &Snapshot) -> DisplayState {
    // +0x57 disables the original reward evaluation. Its cause has not been
    // established as a per-goal failure, so do not invent that meaning here.
    if snapshot.disqualified {
        return DisplayState::Pending;
    }
    let mut all_true = true;
    for condition in [Some(goal.first), goal.second].into_iter().flatten() {
        match condition_satisfied(condition, snapshot) {
            Some(false) if snapshot.won || supported_failure_kind(condition.kind) => {
                return DisplayState::Failed;
            }
            Some(true) => {}
            Some(false) | None => all_true = false,
        }
    }
    // Negative constraints can be true at level entry; they are not completed
    // objectives yet. Recompute each snapshot so checkpoint rewind can recover.
    if snapshot.won && all_true {
        DisplayState::Achieved
    } else {
        DisplayState::Pending
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn goal(kind: i32, threshold: i32) -> Goal {
        Goal {
            first: Condition { kind, threshold },
            second: None,
        }
    }

    #[test]
    fn time_uses_original_integer_seconds_boundary() {
        let mut state = Snapshot {
            elapsed_ms: Some(60_999),
            ..Default::default()
        };
        assert_eq!(evaluate(goal(8, 60), &state), DisplayState::Pending);
        state.elapsed_ms = Some(61_000);
        assert_eq!(evaluate(goal(8, 60), &state), DisplayState::Failed);
    }

    #[test]
    fn verified_upper_bounds_fail_live_only_when_exceeded() {
        for kind in [9, 11] {
            let mut state = Snapshot::default();
            state.metrics[kind as usize] = Some(2);
            assert_eq!(evaluate(goal(kind, 2), &state), DisplayState::Pending);
            state.metrics[kind as usize] = Some(3);
            assert_eq!(evaluate(goal(kind, 2), &state), DisplayState::Failed);
        }
    }

    #[test]
    fn unverified_upper_bounds_do_not_fail_live() {
        for kind in [
            10, 13, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29,
        ] {
            let mut state = Snapshot::default();
            state.metrics[kind as usize] = Some(3);
            assert_eq!(evaluate(goal(kind, 2), &state), DisplayState::Pending);
            state.won = true;
            assert_eq!(evaluate(goal(kind, 2), &state), DisplayState::Failed);
        }
    }

    #[test]
    fn lower_bounds_wait_until_run_ends() {
        for kind in [0, 1, 2, 3, 4, 5, 6, 7, 12, 14] {
            let mut state = Snapshot {
                score: Some(2),
                ..Default::default()
            };
            state.metrics[kind as usize] = Some(2);
            assert_eq!(evaluate(goal(kind, 3), &state), DisplayState::Pending);
            state.won = true;
            assert_eq!(evaluate(goal(kind, 3), &state), DisplayState::Failed);
            assert_eq!(evaluate(goal(kind, 2), &state), DisplayState::Achieved);
        }
    }

    #[test]
    fn known_true_conditions_are_not_achieved_before_winning() {
        let mut state = Snapshot {
            elapsed_ms: Some(0),
            ..Default::default()
        };
        assert_eq!(evaluate(goal(8, 60), &state), DisplayState::Pending);
        state.won = true;
        assert_eq!(evaluate(goal(8, 60), &state), DisplayState::Achieved);
    }

    #[test]
    fn zero_rule_ignores_threshold_including_negative_threshold() {
        let mut state = Snapshot {
            won: true,
            ..Default::default()
        };
        state.metrics[13] = Some(0);
        for threshold in [-1, 0, 99] {
            assert_eq!(
                evaluate(goal(13, threshold), &state),
                DisplayState::Achieved
            );
        }
        state.metrics[13] = Some(1);
        assert_eq!(evaluate(goal(13, 99), &state), DisplayState::Failed);
    }

    #[test]
    fn and_combines_known_conditions() {
        let mut state = Snapshot {
            elapsed_ms: Some(30_000),
            score: Some(100),
            won: true,
            ..Default::default()
        };
        let pair = Goal {
            first: goal(8, 60).first,
            second: Some(goal(0, 100).first),
        };
        assert_eq!(evaluate(pair, &state), DisplayState::Achieved);
        state.score = Some(99);
        assert_eq!(evaluate(pair, &state), DisplayState::Failed);
        state.won = false;
        assert_eq!(evaluate(pair, &state), DisplayState::Pending);
    }

    #[test]
    fn confirmed_failure_wins_over_unknown_in_either_order() {
        let state = Snapshot {
            elapsed_ms: Some(61_000),
            ..Default::default()
        };
        for pair in [
            Goal {
                first: goal(8, 60).first,
                second: Some(goal(15, 1).first),
            },
            Goal {
                first: goal(15, 1).first,
                second: Some(goal(8, 60).first),
            },
        ] {
            assert_eq!(evaluate(pair, &state), DisplayState::Failed);
        }
    }

    #[test]
    fn known_false_after_winning_wins_over_unknown() {
        let state = Snapshot {
            score: Some(1),
            won: true,
            ..Default::default()
        };
        let pair = Goal {
            first: goal(15, 1).first,
            second: Some(goal(0, 2).first),
        };
        assert_eq!(evaluate(pair, &state), DisplayState::Failed);
    }

    #[test]
    fn unknown_condition_prevents_achievement() {
        let state = Snapshot {
            score: Some(100),
            won: true,
            ..Default::default()
        };
        let pair = Goal {
            first: goal(0, 100).first,
            second: Some(goal(15, 1).first),
        };
        assert_eq!(evaluate(pair, &state), DisplayState::Pending);
    }

    #[test]
    fn rollback_recomputes_instead_of_latching_failure() {
        let mut state = Snapshot {
            elapsed_ms: Some(61_000),
            ..Default::default()
        };
        assert_eq!(evaluate(goal(8, 60), &state), DisplayState::Failed);
        state.elapsed_ms = Some(20_000);
        assert_eq!(evaluate(goal(8, 60), &state), DisplayState::Pending);
        state.won = true;
        assert_eq!(evaluate(goal(8, 60), &state), DisplayState::Achieved);
    }

    #[test]
    fn unavailable_and_negative_values_are_unknown_even_after_winning() {
        for bad in [None, Some(-1), Some(i32::MIN)] {
            let state = Snapshot {
                elapsed_ms: bad,
                score: bad,
                won: true,
                metrics: [bad; 30],
                ..Default::default()
            };
            for kind in 0..30 {
                assert_eq!(
                    evaluate(goal(kind, 0), &state),
                    DisplayState::Pending,
                    "kind {kind}, value {bad:?}"
                );
            }
        }
    }

    #[test]
    fn malformed_conditions_remain_unknown() {
        let state = Snapshot {
            elapsed_ms: Some(100_000),
            score: Some(100),
            won: true,
            metrics: [Some(100); 30],
            ..Default::default()
        };
        for kind in [i32::MIN, -1, 15, 30, 31, i32::MAX] {
            assert_eq!(evaluate(goal(kind, 0), &state), DisplayState::Pending);
        }
        for kind in [0, 1, 8, 9, 10, 11, 29] {
            assert_eq!(evaluate(goal(kind, -1), &state), DisplayState::Pending);
        }
    }

    #[test]
    fn original_reward_gate_is_not_failure_evidence() {
        let mut state = Snapshot {
            disqualified: true,
            won: true,
            elapsed_ms: Some(61_000),
            ..Default::default()
        };
        assert_eq!(evaluate(goal(8, 60), &state), DisplayState::Pending);
        state.elapsed_ms = Some(0);
        assert_eq!(evaluate(goal(8, 60), &state), DisplayState::Pending);
    }

    #[test]
    fn safe_integer_extremes_do_not_overflow() {
        let state = Snapshot {
            elapsed_ms: Some(i32::MAX),
            score: Some(i32::MAX),
            won: true,
            ..Default::default()
        };
        assert_eq!(evaluate(goal(8, i32::MAX), &state), DisplayState::Achieved);
        assert_eq!(evaluate(goal(8, 0), &state), DisplayState::Failed);
        assert_eq!(evaluate(goal(0, i32::MAX), &state), DisplayState::Achieved);
    }

    #[test]
    fn live_failure_whitelist_is_explicit_and_closed() {
        for kind in -1..=31 {
            assert_eq!(supported_failure_kind(kind), [8, 9, 11].contains(&kind));
        }
    }
}
