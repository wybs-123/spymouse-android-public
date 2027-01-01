/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! Frame-submission interval measurements, not display refresh or unique-image counts.
use std::time::{Duration, Instant};

#[derive(Debug)]
pub struct Summary {
    pub intervals: usize,
    pub fps: f64,
    pub p50_ms: f64,
    pub p95_ms: f64,
    pub max_ms: f64,
    pub over_25ms: usize,
}

#[derive(Default)]
pub struct FrameTiming {
    window_start: Option<Instant>,
    last: Option<Instant>,
    intervals: Vec<Duration>,
}

impl FrameTiming {
    pub fn record(&mut self, now: Instant) -> Option<Summary> {
        let Some(last) = self.last.replace(now) else {
            self.window_start = Some(now);
            return None;
        };
        self.intervals.push(now.saturating_duration_since(last));
        let elapsed = now.saturating_duration_since(self.window_start.unwrap());
        if elapsed < Duration::from_secs(1) {
            return None;
        }
        let count = self.intervals.len();
        // Retain loading/background stalls in the report; do not improve a
        // benchmark by silently discarding its slow frames.
        self.intervals.sort_unstable();
        let percentile = |percent: usize| {
            self.intervals[(count * percent).div_ceil(100) - 1].as_secs_f64() * 1000.0
        };
        let summary = Summary {
            intervals: count,
            fps: count as f64 / elapsed.as_secs_f64(),
            p50_ms: percentile(50),
            p95_ms: percentile(95),
            max_ms: self.intervals[count - 1].as_secs_f64() * 1000.0,
            over_25ms: self
                .intervals
                .iter()
                .filter(|&&d| d > Duration::from_millis(25))
                .count(),
        };
        self.intervals.clear();
        self.window_start = Some(now);
        Some(summary)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_submission_does_not_invent_an_interval() {
        assert!(FrameTiming::default().record(Instant::now()).is_none());
    }

    #[test]
    fn sixty_intervals_have_correct_rate_and_percentiles() {
        let start = Instant::now();
        let mut counter = FrameTiming::default();
        counter.record(start);
        for i in 1..60 {
            assert!(counter
                .record(start + Duration::from_secs_f64(i as f64 / 60.0))
                .is_none());
        }
        let s = counter
            .record(start + Duration::from_secs(1))
            .expect("one-second report missing");
        assert_eq!(s.intervals, 60);
        assert!((s.fps - 60.0).abs() < 0.00001);
        assert!((s.p50_ms - 1000.0 / 60.0).abs() < 0.00001);
        assert!((s.p95_ms - 1000.0 / 60.0).abs() < 0.00001);
        assert_eq!(s.over_25ms, 0);
    }

    #[test]
    fn long_stall_is_reported_not_filtered_out() {
        let start = Instant::now();
        let mut counter = FrameTiming::default();
        counter.record(start);
        let s = counter
            .record(start + Duration::from_secs(2))
            .expect("stall report missing");
        assert_eq!(s.intervals, 1);
        assert_eq!(s.fps, 0.5);
        assert_eq!(s.max_ms, 2000.0);
        assert_eq!(s.over_25ms, 1);
    }

    #[test]
    fn subsequent_window_does_not_count_old_frames_twice() {
        let start = Instant::now();
        let mut counter = FrameTiming::default();
        counter.record(start);
        counter.record(start + Duration::from_secs(1));
        for i in 1..30 {
            counter
                .record(start + Duration::from_secs(1) + Duration::from_secs_f64(i as f64 / 30.0));
        }
        let s = counter
            .record(start + Duration::from_secs(2))
            .expect("second window missing");
        assert_eq!(s.intervals, 30);
        assert_eq!(s.fps, 30.0);
        assert_eq!(s.over_25ms, 30);
    }
}
