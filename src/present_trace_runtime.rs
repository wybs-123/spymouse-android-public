//! CPU wall-clock probes. No GL queries, JNI calls or borrow held across yield.
use crate::present_trace::{Clock, Path, Segment, State, Stream, Token, Tracer};
use std::{
    cell::RefCell,
    fs::File,
    io::{self, Write},
    path::PathBuf,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

struct Mono(Instant);
impl Clock for Mono {
    fn now_us(&mut self) -> u64 {
        self.0.elapsed().as_micros() as u64
    }
}
struct Session {
    clock: Mono,
    core: Tracer,
    file: File,
    bytes: usize,
    stopped: bool,
}
thread_local! {
    static SESSION: RefCell<Option<Session>> = const { RefCell::new(None) };
    static INIT_FAILED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
const MAX_BYTES: usize = 16 * 1024 * 1024;

fn write_batch(
    core: &mut Tracer,
    out: &mut impl Write,
    bytes: &mut usize,
    limit: usize,
) -> io::Result<bool> {
    let mut batch = Vec::new();
    writeln!(batch, "batch dropped_total={}", core.dropped())?;
    for event in core.events() {
        writeln!(batch, "{event:?}")?;
    }
    if batch.len() > limit.saturating_sub(*bytes) {
        return Ok(false);
    }
    out.write_all(&batch)?;
    out.flush()?;
    *bytes += batch.len();
    // Acknowledge only after the destination accepted the whole batch.
    core.export(&mut io::sink())?;
    Ok(true)
}

pub fn begin(
    enabled: bool,
    directory: impl FnOnce() -> PathBuf,
    thread: usize,
    context: u64,
    path: Path,
) -> Option<Token> {
    if !enabled {
        return None;
    }
    if INIT_FAILED.with(|v| v.get()) {
        return None;
    }
    SESSION.with(|cell| {
        let mut slot = cell.borrow_mut();
        if slot.is_none() {
            let dir = directory();
            let stamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .ok()?
                .as_nanos();
            // create_new never overwrites an earlier capture.
            // At most five captures; never remove prior evidence automatically.
            let count = std::fs::read_dir(&dir)
                .ok()?
                .filter_map(Result::ok)
                .filter(|e| {
                    e.file_name()
                        .to_string_lossy()
                        .starts_with("present-trace-")
                })
                .count();
            if count >= 5 {
                INIT_FAILED.with(|v| v.set(true));
                eprintln!("present trace: archive five captures before starting another");
                return None;
            }
            let file = match File::options()
                .write(true)
                .create_new(true)
                .open(dir.join(format!("present-trace-{stamp}.txt")))
            {
                Ok(file) => file,
                Err(e) => {
                    INIT_FAILED.with(|v| v.set(true));
                    eprintln!("present trace disabled: {e}");
                    return None;
                }
            };
            *slot = Some(Session {
                clock: Mono(Instant::now()),
                core: Tracer::new(true, 8192),
                file,
                bytes: 0,
                stopped: false,
            });
            let s = slot.as_mut().unwrap();
            s.core.state(&mut s.clock, State::Foreground);
        }
        let s = slot.as_mut()?;
        if s.stopped {
            return None;
        }
        s.core.enter(
            &mut s.clock,
            Stream {
                thread: thread as u32,
                context,
            },
            path,
        )
    })
}
pub fn timestamp(token: Option<Token>) -> Option<u64> {
    token?;
    SESSION.with(|c| {
        c.borrow_mut()
            .as_mut()
            .filter(|s| !s.stopped)
            .map(|s| s.clock.now_us())
    })
}
pub fn span(token: Option<Token>, kind: Segment, start: Option<u64>, requested: Option<u64>) {
    let (Some(token), Some(start)) = (token, start) else {
        return;
    };
    SESSION.with(|c| {
        if let Some(s) = c.borrow_mut().as_mut().filter(|s| !s.stopped) {
            s.core.span(&mut s.clock, token, kind, start, requested);
        }
    });
}
fn flush(s: &mut Session) {
    if s.stopped {
        return;
    }
    match write_batch(&mut s.core, &mut s.file, &mut s.bytes, MAX_BYTES) {
        Ok(true) => (),
        Ok(false) => {
            s.stopped = true;
            eprintln!("present trace: size limit reached, capture stopped");
        }
        Err(e) => {
            s.stopped = true;
            eprintln!("present trace: export failed, capture stopped: {e}");
        }
    }
}
pub fn finish(token: Option<Token>) {
    let Some(token) = token else { return };
    SESSION.with(|c| {
        if let Some(s) = c.borrow_mut().as_mut().filter(|s| !s.stopped) {
            s.core.finish(&mut s.clock, token);
            if s.core.events().len() >= 2048 {
                flush(s);
            }
        }
    });
}
pub fn lifecycle(state: State) {
    SESSION.with(|c| {
        if let Some(s) = c.borrow_mut().as_mut().filter(|s| !s.stopped) {
            s.core.state(&mut s.clock, state);
            flush(s);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_export_writes_complete_batch_or_nothing() {
        let mut core = Tracer::new(true, 8);
        let mut clock = Mono(Instant::now());
        core.state(&mut clock, State::Background);
        let (mut out, mut bytes) = (Vec::new(), 0);
        assert!(write_batch(&mut core, &mut out, &mut bytes, 4096).unwrap());
        assert!(String::from_utf8(out.clone())
            .unwrap()
            .contains("Background"));
        assert_eq!(out.len(), bytes);
        assert!(core.events().is_empty());
        core.state(&mut clock, State::Foreground);
        let old = out.len();
        assert!(!write_batch(&mut core, &mut out, &mut bytes, old).unwrap());
        assert_eq!(old, out.len());
        assert_eq!(core.events().len(), 1);
    }
    #[test]
    fn disabled_probe_never_resolves_directory() {
        assert!(begin(false, || panic!("disabled IO"), 0, 0, Path::Fast).is_none());
        assert!(timestamp(None).is_none());
        finish(None);
    }
    #[test]
    fn runtime_exports_real_tokens_spans_and_background_marker() {
        let dir = std::env::temp_dir().join(format!(
            "spymouse-trace-test-{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&dir).unwrap();
        let t = begin(true, || dir.clone(), 3, 8, Path::Fast);
        assert!(t.is_some());
        let start = timestamp(t);
        span(t, Segment::HostSwap, start, None);
        finish(t);
        lifecycle(State::Background);
        let file = std::fs::read_dir(&dir)
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        let data = std::fs::read_to_string(file).unwrap();
        assert!(data.contains("HostSwap"));
        assert!(data.contains("Background"));
        assert!(data.contains("Return"));
        assert!(data.contains("thread: 3"));
    }
}
