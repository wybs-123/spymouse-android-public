/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! Recheck a frame's absolute deadline after presentation work has completed.

use std::time::{Duration, Instant};

/// Presentation itself may consume all or part of the planned frame interval.
/// Never sleep a cached duration or yield for an already-expired deadline.
pub fn remaining_wait(deadline: Option<Instant>, now: Instant) -> Option<Duration> {
    let remaining = deadline?.saturating_duration_since(now);
    (!remaining.is_zero()).then_some(remaining)
}

#[cfg(test)]
mod tests {
    use super::remaining_wait;
    use std::time::{Duration, Instant};

    #[test]
    fn presentation_that_crosses_deadline_does_not_sleep_again() {
        let start = Instant::now();
        let deadline = start + Duration::from_micros(16_667);
        let presentation_started = start + Duration::from_millis(12);
        let presentation_finished = start + Duration::from_millis(17);
        // The old relative-wait calculation would still sleep these 4.667 ms
        // after the presentation, despite already missing this frame's target.
        let stale_wait = deadline.duration_since(presentation_started);
        assert_eq!(stale_wait, Duration::from_micros(4_667));
        assert_eq!(remaining_wait(Some(deadline), presentation_finished), None);
    }

    #[test]
    fn short_presentation_consumes_part_of_the_original_wait() {
        let start = Instant::now();
        let deadline = start + Duration::from_micros(16_667);
        assert_eq!(
            remaining_wait(Some(deadline), start + Duration::from_millis(14)),
            Some(Duration::from_micros(2_667))
        );
    }

    #[test]
    fn exact_deadline_does_not_schedule_a_zero_duration_sleep() {
        let deadline = Instant::now();
        assert_eq!(remaining_wait(Some(deadline), deadline), None);
    }

    #[test]
    fn disabled_or_already_late_limiter_has_no_wait() {
        assert_eq!(remaining_wait(None, Instant::now()), None);
    }

    #[test]
    fn waiting_is_bounded_by_the_existing_deadline_at_sixty_hz() {
        let start = Instant::now();
        let interval = Duration::from_secs_f64(1.0 / 60.0);
        let deadline = start + interval;
        for elapsed_ms in 0..=34 {
            let now = start + Duration::from_millis(elapsed_ms);
            let wait = remaining_wait(Some(deadline), now);
            match wait {
                Some(duration) => {
                    assert!(!duration.is_zero());
                    assert_eq!(now + duration, deadline);
                    assert!(duration <= interval);
                }
                None => assert!(now >= deadline),
            }
        }
    }
}
