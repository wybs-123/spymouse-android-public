/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! SDL lifecycle ordering without host threads or guest dependencies.
//!
//! The caller must stop consuming SDL events at both callback barriers:
//! `PausePending` lets the guest resign before SDL detaches its GL context;
//! `ResumePending` lets it resume before a queued second pause can detach it.
//! Once the resign callback finishes, `begin_wait` reopens the SDL event pump
//! while ordinary guest execution remains suspended.

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Phase {
    #[default]
    Active,
    PausePending,
    Suspended,
    ResumePending,
    Terminating,
}

#[derive(Debug, Default)]
pub struct State {
    phase: Phase,
}

impl State {
    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// Return whether one new guest resign callback should be queued.
    pub fn request_background(&mut self) -> bool {
        if self.phase != Phase::Active {
            return false;
        }
        self.phase = Phase::PausePending;
        true
    }

    /// Acknowledge the resign callback, allowing SDL to finish its pause work.
    pub fn begin_wait(&mut self) {
        if self.phase == Phase::PausePending {
            self.phase = Phase::Suspended;
        }
    }

    /// Record a restored SDL surface/context, without running the guest yet.
    pub fn request_foreground(&mut self) -> bool {
        if !matches!(self.phase, Phase::PausePending | Phase::Suspended) {
            return false;
        }
        self.phase = Phase::ResumePending;
        true
    }

    /// Acknowledge the resume callback and permit normal polling/execution.
    pub fn finish_resume(&mut self) -> bool {
        if self.phase != Phase::ResumePending {
            return false;
        }
        self.phase = Phase::Active;
        true
    }

    pub fn terminate(&mut self) {
        self.phase = Phase::Terminating;
    }

    pub fn waiting(&self) -> bool {
        self.phase == Phase::Suspended
    }

    pub fn is_terminating(&self) -> bool {
        self.phase == Phase::Terminating
    }

    /// Ordinary guest execution is blocked; lifecycle callbacks are exempt.
    pub fn guest_suspended(&self) -> bool {
        self.phase != Phase::Active
    }

    pub fn should_stop_polling(&self) -> bool {
        matches!(
            self.phase,
            Phase::PausePending | Phase::ResumePending | Phase::Terminating
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{Phase, State};

    #[test]
    fn initial_foreground_does_not_create_a_resume_callback() {
        let mut state = State::default();
        assert_eq!(state.phase(), Phase::Active);
        assert!(!state.request_foreground());
        assert!(!state.finish_resume());
        assert!(!state.waiting());
        assert!(!state.guest_suspended());
        assert!(!state.should_stop_polling());
        assert!(!state.is_terminating());
    }

    #[test]
    fn background_creates_only_one_resign_callback_and_polling_barrier() {
        let mut state = State::default();
        assert!(state.request_background());
        assert!(!state.request_background());
        assert_eq!(state.phase(), Phase::PausePending);
        assert!(state.should_stop_polling());
        assert!(state.guest_suspended());
        assert!(!state.waiting());
    }

    #[test]
    fn wait_reopens_polling_without_restarting_guest_execution() {
        let mut state = State::default();
        assert!(state.request_background());
        state.begin_wait();
        state.begin_wait();
        assert_eq!(state.phase(), Phase::Suspended);
        assert!(state.waiting());
        assert!(state.guest_suspended());
        assert!(!state.should_stop_polling());
        assert!(!state.request_background());
        assert!(!state.finish_resume());
    }

    #[test]
    fn foreground_stops_polling_until_resume_is_acknowledged() {
        let mut state = State::default();
        assert!(state.request_background());
        state.begin_wait();
        assert!(state.request_foreground());
        assert!(!state.request_foreground());
        assert_eq!(state.phase(), Phase::ResumePending);
        assert!(state.should_stop_polling());
        assert!(state.guest_suspended());
        assert!(!state.waiting());
        // Caller must leave the next SDL background event in SDL's queue at
        // this barrier. It can be consumed after finish_resume, not before.
        assert!(!state.request_background());
        assert_eq!(state.phase(), Phase::ResumePending);
        assert!(state.finish_resume());
        assert_eq!(state.phase(), Phase::Active);
        assert!(!state.should_stop_polling());
        assert!(!state.guest_suspended());
    }

    #[test]
    fn queued_background_starts_a_new_cycle_after_resume() {
        let mut state = State::default();
        for _ in 0..20 {
            assert!(state.request_background());
            state.begin_wait();
            assert!(state.request_foreground());
            assert!(state.finish_resume());
        }
        assert!(state.request_background());
        assert_eq!(state.phase(), Phase::PausePending);
    }

    #[test]
    fn early_foreground_is_not_lost_when_entering_wait() {
        let mut state = State::default();
        assert!(state.request_background());
        assert!(state.request_foreground());
        state.begin_wait();
        assert_eq!(state.phase(), Phase::ResumePending);
        assert!(state.should_stop_polling());
        assert!(state.finish_resume());
    }

    #[test]
    fn begin_wait_does_not_pause_an_active_app() {
        let mut state = State::default();
        state.begin_wait();
        assert_eq!(state.phase(), Phase::Active);
    }

    #[test]
    fn termination_is_absorbing_from_every_phase() {
        for phase in [
            Phase::Active,
            Phase::PausePending,
            Phase::Suspended,
            Phase::ResumePending,
            Phase::Terminating,
        ] {
            let mut state = State { phase };
            state.terminate();
            state.terminate();
            state.begin_wait();
            assert!(!state.request_background());
            assert!(!state.request_foreground());
            assert!(!state.finish_resume());
            assert_eq!(state.phase(), Phase::Terminating);
            assert!(state.is_terminating());
            assert!(state.guest_suspended());
            assert!(state.should_stop_polling());
            assert!(!state.waiting());
        }
    }
}
