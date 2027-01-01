//! Pure, independently testable upload layout for the opaque world-six pilot.
pub fn source_enabled(index: usize, modes: (bool, bool, bool)) -> bool {
    match index {
        0..=2 => modes.0,
        3..=5 => modes.1,
        6..=9 => modes.2,
        _ => false,
    }
}

#[test]
fn independent_source_switches() {
    for mask in 0..8 {
        let modes = (mask & 1 != 0, mask & 2 != 0, mask & 4 != 0);
        for index in 0..12 {
            let bit = match index { 0..=2 => 1, 3..=5 => 2, 6..=9 => 4, _ => 0 };
            assert_eq!(source_enabled(index, modes), mask & bit != 0);
        }
    }
}
pub fn padded_rgb(rgba: &[u8], width: usize, height: usize, side: usize) -> Option<Vec<u8>> {
    if side > 2048 { return None; }
    padded_rgb_rect(rgba, width, height, side, side)
}

pub fn padded_rgb_rect(rgba: &[u8], width: usize, height: usize, tw: usize, th: usize) -> Option<Vec<u8>> {
    let input_len = width.checked_mul(height)?.checked_mul(4)?;
    let output_len = tw.checked_mul(th)?.checked_mul(3)?;
    if tw > 4096 || th > 4096
        || width > tw
        || height > th
        || rgba.len() != input_len
        || rgba.chunks_exact(4).any(|p| p[3] != 255)
    {
        return None;
    }
    let mut out = vec![0; output_len];
    for y in 0..height {
        for x in 0..width {
            let src = ((height - 1 - y) * width + x) * 4;
            let dst = (y * tw + x) * 3;
            out[dst..dst + 3].copy_from_slice(&rgba[src..src + 3]);
        }
    }
    Some(out)
}

pub fn padded_rgba(rgba: &[u8], w: usize, h: usize, tw: usize, th: usize) -> Option<Vec<u8>> {
    if tw > 4096
        || th > 4096
        || w > tw
        || h > th
        || rgba.len() != w.checked_mul(h)?.checked_mul(4)?
    {
        return None;
    }
    let mut out = vec![0; tw.checked_mul(th)?.checked_mul(4)?];
    for y in 0..h {
        out[y * tw * 4..y * tw * 4 + w * 4]
            .copy_from_slice(&rgba[(h - 1 - y) * w * 4..(h - y) * w * 4]);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn non_square_rgb_preserves_uv_and_padding() {
        let data = [10,20,30,255,40,50,60,255];
        let out = padded_rgb_rect(&data, 1, 2, 2, 4).unwrap();
        assert_eq!(out.len(), 24);
        assert_eq!(&out[..9], &[40,50,60,0,0,0,10,20,30]);
        assert!(out[9..].iter().all(|&b| b == 0));
        assert!(padded_rgb_rect(&data, 1, 2, 1, 1).is_none());
    }
    #[test]
    fn run_extent_preserves_all_rows_and_zero_padding() {
        let mut data = vec![17; 592 * 2368 * 4];
        data[..4].copy_from_slice(&[200, 100, 50, 7]);
        let out = padded_rgba(&data, 592, 2368, 1024, 4096).unwrap();
        assert_eq!(out.len(), 16 * 1024 * 1024);
        let first = 2367 * 1024 * 4;
        assert_eq!(&out[first..first + 4], &[200, 100, 50, 7]);
        for y in 0..2368 {
            assert!(out[(y * 1024 + 592) * 4..(y + 1) * 1024 * 4].iter().all(|&b| b == 0));
        }
        assert!(out[2368 * 1024 * 4..].iter().all(|&b| b == 0));
    }
    #[test]
    fn straight_alpha_is_not_multiplied_and_rows_flip() {
        assert_eq!(
            padded_rgba(&[200, 100, 50, 7, 40, 30, 20, 128], 1, 2, 2, 2).unwrap(),
            vec![40, 30, 20, 128, 0, 0, 0, 0, 200, 100, 50, 7, 0, 0, 0, 0]
        );
    }
    #[test]
    fn sniff_extent_and_invalid_layouts() {
        let data = vec![17; 2368 * 148 * 4];
        let out = padded_rgba(&data, 2368, 148, 4096, 256).unwrap();
        assert_eq!(out.len(), 4096 * 256 * 4);
        assert!(out[2368 * 4..4096 * 4].iter().all(|&b| b == 0));
        assert!(out[148 * 4096 * 4..].iter().all(|&b| b == 0));
        assert!(padded_rgba(&[], usize::MAX, 2, 4096, 256).is_none());
        assert!(padded_rgba(&data, 2368, 148, 2048, 256).is_none());
    }
    #[test]
    fn flips_rows_and_preserves_padding() {
        assert_eq!(
            padded_rgb(&[1, 2, 3, 255, 4, 5, 6, 255], 1, 2, 3).unwrap(),
            vec![4, 5, 6, 0, 0, 0, 0, 0, 0, 1, 2, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
        );
    }
    #[test]
    fn rejects_invalid_input() {
        assert!(padded_rgb(&[1, 2, 3, 0], 1, 1, 2).is_none());
        assert!(padded_rgb(&[1, 2, 3, 255], 1, 1, 0).is_none());
        assert!(padded_rgb(&[], 1, 1, 2).is_none());
        assert!(padded_rgb(&[], usize::MAX, 2, 2).is_none());
        assert!(padded_rgb(&[], 0, 0, 4096).is_none());
    }
    #[test]
    fn real_road_extent_is_doubled_without_stretching() {
        let mut rgba = vec![255; 1920 * 1280 * 4];
        rgba[..4].copy_from_slice(&[10, 20, 30, 255]);
        let result = padded_rgb(&rgba, 1920, 1280, 2048).unwrap();
        assert_eq!(result.len(), 2048 * 2048 * 3);
        assert_eq!(&result[1279 * 2048 * 3..1279 * 2048 * 3 + 3], &[10, 20, 30]);
        assert!(result[1920 * 3..2048 * 3].iter().all(|&b| b == 0));
        assert!(result[1280 * 2048 * 3..].iter().all(|&b| b == 0));
    }
}
