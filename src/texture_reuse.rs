//! Compositor-owned RGBA8 storage; never reuse after name or size changes.
pub fn can_update(storage: Option<(u32, u32, u32)>, texture: u32, size: (u32, u32)) -> bool {
    size.0 != 0 && size.1 != 0 && storage == Some((texture, size.0, size.1))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stable_hd_frame_reuses_storage() {
        assert!(can_update(Some((7, 2048, 1536)), 7, (2048, 1536)));
    }
    #[test]
    fn first_frame_resize_and_new_texture_allocate() {
        for storage in [None, Some((8, 2048, 1536)), Some((7, 1024, 768)), Some((7,1536,2048))] {
            assert!(!can_update(storage, 7, (2048, 1536)));
        }
    }
    #[test]
    fn empty_texture_never_subupdates() {
        assert!(!can_update(Some((7,0,0)), 7, (0,0)));
    }
}
