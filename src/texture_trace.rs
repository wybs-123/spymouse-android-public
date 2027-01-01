//! Bounded, opt-in upload diagnostics. Never rewrites guest textures.
use std::sync::atomic::{AtomicUsize, Ordering};

const MAX_EVENTS: usize = 512;
const MAX_HASH_BYTES: usize = 64 * 1024 * 1024;
static EVENTS: AtomicUsize = AtomicUsize::new(0);
static HASH_BYTES: AtomicUsize = AtomicUsize::new(0);
static MAP_HASH_BYTES: AtomicUsize = AtomicUsize::new(0);

fn reserve(counter: &AtomicUsize, amount: usize, limit: usize) -> bool {
    counter.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |used| {
        used.checked_add(amount).filter(|&next| next <= limit)
    }).is_ok()
}

pub fn event(enabled: bool) -> bool {
    enabled && reserve(&EVENTS, 1, MAX_EVENTS)
}

#[derive(Debug, PartialEq)]
pub struct Layout {
    pub row_bytes: usize,
    pub stride: usize,
    pub rows: usize,
    pub span: usize,
}

/// Span excludes unused padding after the last row. Hash only row_bytes per row.
pub fn layout(width: i32, height: i32, channels: usize, alignment: i32) -> Result<Layout, &'static str> {
    if channels != 3 && channels != 4 { return Err("unsupported-format"); }
    if ![1,2,4,8].contains(&alignment) { return Err("invalid-alignment"); }
    if width <= 0 || height <= 0 { return Err("empty-or-invalid-size"); }
    let row_bytes = (width as usize).checked_mul(channels).ok_or("size-overflow")?;
    let stride = row_bytes.checked_add(alignment as usize - 1).ok_or("size-overflow")?
        / alignment as usize * alignment as usize;
    let rows = height as usize;
    let span = stride.checked_mul(rows-1).and_then(|n| n.checked_add(row_bytes)).ok_or("size-overflow")?;
    if span > 16*1024*1024 { return Err("upload-too-large"); }
    Ok(Layout { row_bytes, stride, rows, span })
}

pub fn hash_budget(bytes: usize, width: i32, height: i32) -> bool {
    // Reserve a separate bounded pool for the observed chapter atlases so menu
    // and font uploads cannot consume it. Size is a priority, NEVER an identity.
    if width == 1024 && height == 1024 {
        reserve(&MAP_HASH_BYTES, bytes, 256 * 1024 * 1024)
    } else {
        reserve(&HASH_BYTES, bytes, MAX_HASH_BYTES)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn size_checks() {
        assert_eq!(layout(1024,768,4,1).unwrap().span,3145728);
        assert!(layout(0,5,4,1).is_err());
        assert!(layout(-1,5,4,1).is_err());
        assert!(layout(2048,4096,4,1).is_err());
        assert!(layout(3,5,1,1).is_err());
    }
    #[test] fn rgb_padding_excludes_last_padding() {
        assert_eq!(layout(3,2,3,4).unwrap(), Layout {row_bytes:9,stride:12,rows:2,span:21});
        assert_eq!(layout(3,2,3,1).unwrap().span,18);
        assert!(layout(3,2,3,3).is_err());
    }
    #[test] fn rgba_alignment_eight() {
        assert_eq!(layout(3,2,4,8).unwrap(), Layout {row_bytes:12,stride:16,rows:2,span:28});
    }
    #[test] fn bounded_budget_does_not_wrap() {
        let c=AtomicUsize::new(0);
        assert!(reserve(&c,3,4));
        assert!(!reserve(&c,2,4));
        assert!(!reserve(&c,usize::MAX,4));
        assert!(reserve(&c,1,4));
        assert!(!reserve(&c,1,4));
        assert_eq!(c.load(Ordering::Relaxed),4);
    }
    #[test] fn disabled_does_not_consume_events() {
        assert!(!event(false));
    }
}
