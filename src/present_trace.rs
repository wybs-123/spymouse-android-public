//! Diagnostic bookkeeping, independently testable without GL/SDL.
//! Timestamps are CPU-side monotonic microseconds, NOT GPU execution time.
use std::collections::{HashMap, VecDeque};

pub trait Clock {
    fn now_us(&mut self) -> u64;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Stream {
    pub thread: u32,
    pub context: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Token(u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Foreground,
    Loading,
    InGame,
    Ui,
    Background,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Path {
    Fast,
    Readback,
    Skip,
    Compositor,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Segment {
    HostSwap,
    CopyTex,
    ReadPixels,
    Fbo,
    LockWait,
    SwapBuffers,
    Yield,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Data {
    Enter {
        interval_us: Option<u64>,
        crossed_state: bool,
    },
    Return {
        duration_us: u64,
        crossed_state: bool,
    },
    Span {
        kind: Segment,
        start_us: u64,
        requested_us: Option<u64>,
    },
    StateChange,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Event {
    pub at_us: u64,
    pub token: Option<Token>,
    pub stream: Option<Stream>,
    pub seq: u64,
    pub state: State,
    pub path: Option<Path>,
    pub data: Data,
}

struct Open {
    stream: Stream,
    seq: u64,
    at: u64,
    epoch: u64,
    path: Path,
}
struct Previous {
    seq: u64,
    at: u64,
    epoch: u64,
}
/// Owned by the scheduler thread. Guest thread IDs distinguish interleaved
/// coroutines; this is NOT a lock-free collector for concurrent native threads.
pub struct Tracer {
    enabled: bool,
    capacity: usize,
    events: VecDeque<Event>,
    dropped: u64,
    state: State,
    epoch: u64,
    next_token: u64,
    previous: HashMap<Stream, Previous>,
    open: HashMap<Token, Open>,
}
impl Tracer {
    pub fn export(&mut self, out: &mut impl std::io::Write) -> std::io::Result<()> {
        writeln!(out, "batch dropped_total={}", self.dropped)?;
        for event in &self.events {
            writeln!(out, "{event:?}")?;
        }
        out.flush()?;
        self.events.clear();
        Ok(())
    }
    pub fn new(enabled: bool, capacity: usize) -> Self {
        let enabled = enabled && capacity != 0;
        Self {
            enabled,
            capacity,
            events: VecDeque::with_capacity(if enabled { capacity } else { 0 }),
            dropped: 0,
            state: State::Loading,
            epoch: 0,
            next_token: 0,
            previous: HashMap::new(),
            open: HashMap::new(),
        }
    }
    fn emit(&mut self, event: Event) {
        if self.events.len() == self.capacity {
            self.events.pop_front();
            self.dropped = self.dropped.saturating_add(1);
        }
        self.events.push_back(event);
    }
    /// None means disabled or collection capacity exhausted; never interrupt
    /// guest execution on account of a diagnostic failure.
    pub fn enter(&mut self, c: &mut dyn Clock, s: Stream, p: Path) -> Option<Token> {
        if !self.enabled {
            return None;
        }
        if self.open.len() >= self.capacity
            || (!self.previous.contains_key(&s) && self.previous.len() >= self.capacity)
        {
            self.dropped = self.dropped.saturating_add(1);
            return None;
        }
        let id = self.next_token.checked_add(1)?;
        let at = c.now_us();
        let previous = self.previous.get(&s);
        let seq = previous.map_or(Some(1), |v| v.seq.checked_add(1))?;
        let interval_us = previous.and_then(|v| at.checked_sub(v.at));
        let crossed_state = previous.is_some_and(|v| v.epoch != self.epoch);
        self.next_token = id;
        let token = Token(id);
        self.previous.insert(
            s,
            Previous {
                seq,
                at,
                epoch: self.epoch,
            },
        );
        self.open.insert(
            token,
            Open {
                stream: s,
                seq,
                at,
                epoch: self.epoch,
                path: p,
            },
        );
        self.emit(Event {
            at_us: at,
            token: Some(token),
            stream: Some(s),
            seq,
            state: self.state,
            path: Some(p),
            data: Data::Enter {
                interval_us,
                crossed_state,
            },
        });
        Some(token)
    }
    pub fn finish(&mut self, c: &mut dyn Clock, t: Token) -> bool {
        if !self.enabled {
            return false;
        }
        let Some(o) = self.open.get(&t) else {
            return false;
        };
        let at = c.now_us();
        let Some(duration_us) = at.checked_sub(o.at) else {
            return false;
        };
        let event = Event {
            at_us: at,
            token: Some(t),
            stream: Some(o.stream),
            seq: o.seq,
            state: self.state,
            path: Some(o.path),
            data: Data::Return {
                duration_us,
                crossed_state: o.epoch != self.epoch,
            },
        };
        self.open.remove(&t);
        self.emit(event);
        true
    }
    /// Save raw spans rather than claiming they are exclusive CPU work.
    /// Nested calls, yield and swap may overlap; never sum these blindly.
    /// start must come from the SAME monotonic epoch as c.now_us().
    pub fn span(
        &mut self,
        c: &mut dyn Clock,
        t: Token,
        k: Segment,
        start: u64,
        requested: Option<u64>,
    ) -> bool {
        if !self.enabled {
            return false;
        }
        let Some(o) = self.open.get(&t) else {
            return false;
        };
        let at = c.now_us();
        if start < o.at || start > at {
            return false;
        }
        let event = Event {
            at_us: at,
            token: Some(t),
            stream: Some(o.stream),
            seq: o.seq,
            state: self.state,
            path: Some(o.path),
            data: Data::Span {
                kind: k,
                start_us: start,
                requested_us: requested,
            },
        };
        self.emit(event);
        true
    }
    pub fn state(&mut self, c: &mut dyn Clock, s: State) {
        if !self.enabled {
            return;
        }
        if s != self.state {
            self.epoch = self.epoch.saturating_add(1);
        }
        self.state = s;
        let at = c.now_us();
        self.emit(Event {
            at_us: at,
            token: None,
            stream: None,
            seq: 0,
            state: s,
            path: None,
            data: Data::StateChange,
        });
    }
    pub fn events(&self) -> &VecDeque<Event> {
        &self.events
    }
    /// Overwritten events plus rejected starts (capacity limit).
    /// A nonzero value means the trace is incomplete.
    pub fn dropped(&self) -> u64 {
        self.dropped
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn export_preserves_fields_and_drains_only_after_success() {
        let (mut t, mut c) = (Tracer::new(true, 8), Time::default());
        let a = t.enter(&mut c, s(2, 7), Path::Fast).unwrap();
        c.us = 42;
        t.span(&mut c, a, Segment::CopyTex, 0, None);
        t.finish(&mut c, a);
        let mut out = Vec::new();
        t.export(&mut out).unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("CopyTex"));
        assert!(text.contains("duration_us: 42"));
        assert!(text.contains("thread: 2"));
        assert!(t.events().is_empty());
        t.state(&mut c, State::Background);
        struct Broken;
        impl std::io::Write for Broken {
            fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
                Err(std::io::ErrorKind::Other.into())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        assert!(t.export(&mut Broken).is_err());
        assert_eq!(t.events().len(), 1);
    }
    // These deterministic tests validate bookkeeping only, not GL, EGL,
    // physical display FPS, GPU cost or native-thread synchronization.
    #[derive(Default)]
    struct Time {
        us: u64,
        calls: usize,
    }
    impl Clock for Time {
        fn now_us(&mut self) -> u64 {
            self.calls += 1;
            self.us
        }
    }
    fn s(thread: u32, context: u64) -> Stream {
        Stream { thread, context }
    }
    #[test]
    fn interval_includes_work_between_present_calls() {
        let (mut t, mut c) = (Tracer::new(true, 16), Time::default());
        let a = t.enter(&mut c, s(0, 1), Path::Fast).unwrap();
        assert_eq!(
            t.events()[0].data,
            Data::Enter {
                interval_us: None,
                crossed_state: false
            }
        );
        c.us = 2_000;
        assert!(t.finish(&mut c, a));
        c.us = 16_667;
        t.enter(&mut c, s(0, 1), Path::Fast);
        assert_eq!(
            t.events()[1].data,
            Data::Return {
                duration_us: 2_000,
                crossed_state: false
            }
        );
        assert_eq!(
            t.events()[2].data,
            Data::Enter {
                interval_us: Some(16_667),
                crossed_state: false
            }
        );
    }
    #[test]
    fn overlapping_threads_contexts_and_nested_calls_keep_identity() {
        let (mut t, mut c) = (Tracer::new(true, 32), Time::default());
        let a = t.enter(&mut c, s(0, 1), Path::Fast).unwrap();
        c.us = 1;
        let b = t.enter(&mut c, s(1, 1), Path::Skip).unwrap();
        c.us = 2;
        let d = t.enter(&mut c, s(0, 2), Path::Readback).unwrap();
        c.us = 3;
        let nested = t.enter(&mut c, s(0, 1), Path::Fast).unwrap();
        assert_eq!(
            t.events().iter().map(|e| e.seq).collect::<Vec<_>>(),
            vec![1, 1, 1, 2]
        );
        for token in [d, b, nested, a] {
            c.us += 1;
            assert!(t.finish(&mut c, token));
        }
        assert_eq!(t.events()[7].token, Some(a));
        assert_eq!(t.events()[5].stream, Some(s(1, 1)));
        assert!(!t.finish(&mut c, a));
    }
    #[test]
    fn segments_and_lifecycle_survive_in_event_output() {
        let (mut t, mut c) = (Tracer::new(true, 32), Time::default());
        t.state(&mut c, State::InGame);
        let a = t.enter(&mut c, s(0, 1), Path::Fast).unwrap();
        for kind in [
            Segment::CopyTex,
            Segment::ReadPixels,
            Segment::Fbo,
            Segment::LockWait,
            Segment::SwapBuffers,
            Segment::Yield,
        ] {
            let start = c.us;
            c.us += 10;
            assert!(t.span(&mut c, a, kind, start, Some(4)));
            assert_eq!(
                t.events().back().unwrap().data,
                Data::Span {
                    kind,
                    start_us: start,
                    requested_us: Some(4)
                }
            );
        }
        t.state(&mut c, State::Background);
        c.us += 5_000_000;
        t.state(&mut c, State::InGame);
        assert!(t.finish(&mut c, a));
        assert!(matches!(
            t.events().back().unwrap().data,
            Data::Return {
                crossed_state: true,
                ..
            }
        ));
        assert!(t
            .events()
            .iter()
            .any(|e| e.data == Data::StateChange && e.state == State::Background));
        t.enter(&mut c, s(0, 1), Path::Fast);
        assert!(matches!(
            t.events().back().unwrap().data,
            Data::Enter {
                interval_us: Some(5_000_060),
                crossed_state: true
            }
        ));
    }
    #[test]
    fn overflow_preserves_order_and_preallocated_storage() {
        let (mut t, mut c) = (Tracer::new(true, 4), Time::default());
        let allocation = t.events().capacity();
        for n in 0..100 {
            c.us = n;
            t.state(&mut c, State::Ui);
        }
        assert_eq!(t.dropped(), 96);
        assert_eq!(
            t.events().iter().map(|e| e.at_us).collect::<Vec<_>>(),
            vec![96, 97, 98, 99]
        );
        assert_eq!(t.events().capacity(), allocation);
    }
    #[test]
    fn disabled_and_zero_capacity_do_not_read_clock() {
        for (enabled, cap) in [(false, 8), (true, 0)] {
            let (mut t, mut c) = (Tracer::new(enabled, cap), Time::default());
            assert_eq!(t.enter(&mut c, s(0, 1), Path::Fast), None);
            t.state(&mut c, State::Background);
            assert!(!t.finish(&mut c, Token(1)));
            assert!(!t.span(&mut c, Token(1), Segment::CopyTex, 0, None));
            assert_eq!(c.calls, 0);
            assert!(t.events().is_empty());
        }
    }
    #[test]
    fn invalid_span_is_rejected_without_destroying_open_frame() {
        let (mut t, mut c) = (Tracer::new(true, 8), Time::default());
        c.us = 10;
        let a = t.enter(&mut c, s(0, 1), Path::Fast).unwrap();
        c.us = 20;
        assert!(!t.span(&mut c, a, Segment::CopyTex, 9, None));
        assert!(!t.span(&mut c, a, Segment::CopyTex, 21, None));
        assert!(t.finish(&mut c, a));
        assert_eq!(t.events().len(), 2);
    }

    #[test]
    fn capacity_rejection_does_not_panic_or_lose_existing_open_frames() {
        let (mut t, mut c) = (Tracer::new(true, 1), Time::default());
        let a = t.enter(&mut c, s(0, 1), Path::Fast).unwrap();
        assert!(t.enter(&mut c, s(0, 1), Path::Skip).is_none());
        assert!(t.finish(&mut c, a));
        assert!(t.enter(&mut c, s(0, 2), Path::Skip).is_none());
        assert_eq!(t.open.len(), 0);
        assert_eq!(t.previous.len(), 1);
        assert_eq!(t.dropped(), 3); // Two rejected starts + one overwritten event.
        assert!(t.enter(&mut c, s(0, 1), Path::Fast).is_some());
    }

    #[test]
    fn clock_regression_does_not_fabricate_duration_or_remove_frame() {
        let (mut t, mut c) = (Tracer::new(true, 8), Time::default());
        c.us = 100;
        let a = t.enter(&mut c, s(0, 1), Path::Fast).unwrap();
        c.us = 99;
        assert!(!t.finish(&mut c, a));
        c.us = 105;
        assert!(t.finish(&mut c, a));
        assert_eq!(
            t.events().back().unwrap().data,
            Data::Return {
                duration_us: 5,
                crossed_state: false
            }
        );
    }

    #[test]
    fn buffer_overwrite_does_not_corrupt_open_token() {
        let (mut t, mut c) = (Tracer::new(true, 2), Time::default());
        let a = t.enter(&mut c, s(0, 1), Path::Readback).unwrap();
        for _ in 0..10 {
            t.state(&mut c, State::Ui);
        }
        c.us = 30;
        assert!(t.finish(&mut c, a));
        let event = t.events().back().unwrap();
        assert_eq!(event.token, Some(a));
        assert_eq!(event.path, Some(Path::Readback));
        assert_eq!(t.dropped(), 10);
    }

    #[test]
    fn readback_and_compositor_are_separate_calls_not_exclusive_frame_types() {
        let (mut t, mut c) = (Tracer::new(true, 8), Time::default());
        let a = t.enter(&mut c, s(0, 1), Path::Readback).unwrap();
        c.us = 10;
        t.span(&mut c, a, Segment::ReadPixels, 0, None);
        t.finish(&mut c, a);
        let b = t.enter(&mut c, s(0, 2), Path::Compositor).unwrap();
        c.us = 20;
        t.span(&mut c, b, Segment::SwapBuffers, 10, None);
        t.finish(&mut c, b);
        let spans: Vec<_> = t
            .events()
            .iter()
            .filter(|e| matches!(e.data, Data::Span { .. }))
            .collect();
        assert_eq!(spans.len(), 2);
        assert_eq!(spans[0].path, Some(Path::Readback));
        assert_eq!(spans[1].path, Some(Path::Compositor));
    }
}
