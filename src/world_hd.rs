//! Opt-in exact-fingerprint HD assets. Guest dimensions and UVs remain unchanged.
use crate::gles::{gles11_raw as gl, GLES};
use crate::world_hd_layout::{padded_rgb_rect, padded_rgba, source_enabled};
use sha1::{Digest, Sha1};
use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::rc::Rc;

// digest, asset, decoded width/height, guest upload width/height, format
const SOURCES: [(&str, &str, usize, usize, i32, i32, u32); 10] = [
    (
        "dbee58d81d0e0af954f0e24578b0321d09862de8",
        "world06-hd/world06_map01.png",
        2048,
        1536,
        1024,
        1024,
        gl::RGB,
    ),
    (
        "07b47836d540f64ffcb8ee7e6939a3025a7e6428",
        "world06-hd/world06_map03.png",
        1920,
        1280,
        1024,
        1024,
        gl::RGB,
    ),
    (
        "86bf953dd72ad066dcf9c63667f07f4e2e75f62a",
        "world06-hd/world06_map03_hasendpath.png",
        1920,
        1280,
        1024,
        1024,
        gl::RGB,
    ),
    (
        "2ae5f8215ba75c3efdb9882334c2f9dd76928a19",
        "player-hd/player_idle-hd-v2.png",
        1184,
        592,
        1024,
        512,
        gl::RGBA,
    ),
    (
        "e3d972e389ec00664778a87835081b2d46a18537",
        "player-hd/player_sniff-hd-v2.png",
        2368,
        148,
        2048,
        128,
        gl::RGBA,
    ),
    (
        "a99c7aa255260621b11634335f20466b1ee6e670",
        "player-hd/player_run-hd-v1.png",
        592,
        2368,
        512,
        2048,
        gl::RGBA,
    ),
    (
        // Original guest libjpeg/readJPG replay; exact match in 3.3.10 log.
        "224d0ae2fbb2dc9ad94490edf08b7c38c26b8a7e",
        "room-hd/map10-hd-v2.png",
        2048,
        1536,
        1024,
        1024,
        gl::RGB,
    ),
    (
        "1610d41e8c64f510408f492802e35700c0de5bf7",
        "room-hd/map11-hd-v2.png",
        2048, 1536, 1024, 1024, gl::RGB,
    ),
    (
        "b69096b738b72b94c48101ec28e3e0dc57895a3a",
        "room-hd/map18-hd-v2.png",
        2048, 1536, 1024, 1024, gl::RGB,
    ),
    (
        "d1a5b44350c1c2185e9f3b76b67358dec3382481",
        "room-hd/map18_1-hd-v2.png",
        2048, 1536, 1024, 1024, gl::RGB,
    ),
];

type Source = (&'static str, &'static str, usize, usize, i32, i32, u32, u32, bool);
const EXTRA_SOURCES: &[Source] = include!("world_hd_batch_sources.rs");
fn sources() -> impl Iterator<Item = Source> {
    SOURCES.iter().map(|s| (s.0,s.1,s.2,s.3,s.4,s.5,s.6,gl::UNSIGNED_BYTE,false)).chain(EXTRA_SOURCES.iter().copied())
}
fn source(index: usize) -> Source {
    sources().nth(index).unwrap()
}
fn enabled(index: usize, modes: (bool, bool, bool)) -> bool {
    if index >= SOURCES.len() { modes.0 } else { source_enabled(index, modes) }
}

struct Original {
    source_index: usize,
    bytes: Vec<u8>,
    width: i32,
    height: i32,
    format: u32,
    kind: u32,
}

/// Shared by contexts in the same sharegroup, dropped with the last context.
#[derive(Default)]
pub struct State {
    originals: HashMap<u32, Original>,
    blocked: HashSet<u32>,
    cache: crate::world_hd_cache::Cache,
}

fn load(index: usize) -> Result<Vec<u8>, String> {
    let (_, name, width, height, uw, uh, format, _, white) = source(index);
    let mut bytes = Vec::new();
    crate::paths::ResourceFile::open(name)
        .map_err(|e| format!("{e:?}"))?
        .get()
        .take(32 * 1024 * 1024)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    // Validate IHDR before invoking the decoder; these are bounded packaged assets.
    if bytes.len() < 24
        || &bytes[..8] != b"\x89PNG\r\n\x1a\n"
        || &bytes[12..16] != b"IHDR"
        || u32::from_be_bytes(bytes[16..20].try_into().unwrap()) != width as u32
        || u32::from_be_bytes(bytes[20..24].try_into().unwrap()) != height as u32
    {
        return Err("unexpected PNG dimensions/header".into());
    }
    if format == gl::RGBA {
        let (size, mut rgba) = crate::image::Image::straight_rgba(&bytes)?;
        if white {
            for pixel in rgba.chunks_exact_mut(4) {
                if pixel[3] == 0 { pixel[..3].fill(255); }
            }
        }
        if size != (width as u32, height as u32) {
            return Err("decoded dimensions".into());
        }
        return padded_rgba(&rgba, width, height, uw as usize * 2, uh as usize * 2)
            .ok_or_else(|| "invalid RGBA layout".into());
    }
    let image = crate::image::Image::from_bytes(&bytes)?;
    if image.dimensions() != (width as u32, height as u32) {
        return Err("decoded dimensions".into());
    }
    padded_rgb_rect(image.pixels(), width, height, uw as usize * 2, uh as usize * 2)
        .ok_or_else(|| "non-opaque RGB candidate".into())
}

impl State {
    pub fn delete(&mut self, textures: &[u32]) {
        for texture in textures {
            self.originals.remove(texture);
            self.blocked.remove(texture);
        }
    }

    /// Restore before any guest write whose pixel coordinates were not doubled.
    pub unsafe fn restore_bound(&mut self, gles: &mut dyn GLES, target: u32) {
        if target != gl::TEXTURE_2D {
            return;
        }
        let mut texture = 0;
        gles.GetIntegerv(gl::TEXTURE_BINDING_2D, &mut texture);
        if self.originals.contains_key(&(texture as u32)) {
            self.restore(gles, texture as u32);
        }
    }

    pub unsafe fn restore(&mut self, gles: &mut dyn GLES, texture: u32) {
        if texture == 0 {
            return;
        }
        // FBO attachments also stay excluded from subsequent full replacements.
        self.blocked.insert(texture);
        if let Some(original) = self.originals.remove(&texture) {
            let mut previous = 0;
            gles.GetIntegerv(gl::TEXTURE_BINDING_2D, &mut previous);
            gles.BindTexture(gl::TEXTURE_2D, texture);
            gles.TexImage2D(
                gl::TEXTURE_2D,
                0,
                original.format as i32,
                original.width,
                original.height,
                0,
                original.format,
                original.kind,
                original.bytes.as_ptr().cast(),
            );
            gles.BindTexture(gl::TEXTURE_2D, previous as u32);
            log_no_panic!("world-hd fallback texture={texture}");
        }
    }

    /// Called for every full upload, including uploads that reuse a texture name.
    pub unsafe fn upload(
        &mut self,
        gles: &mut dyn GLES,
        target: u32,
        level: i32,
        internal: i32,
        width: i32,
        height: i32,
        border: i32,
        format: u32,
        kind: u32,
        pixels: *const std::ffi::c_void,
        modes: (bool, bool, bool),
    ) -> bool {
        if target != gl::TEXTURE_2D {
            return false;
        }
        let mut texture = 0;
        gles.GetIntegerv(gl::TEXTURE_BINDING_2D, &mut texture);
        let texture = texture as u32;
        if level != 0 {
            self.restore(gles, texture);
            return false;
        }
        let previous = self.originals.remove(&texture);
        if texture == 0
            || self.blocked.contains(&texture)
            || self.originals.len() >= 64
            || border != 0
            || pixels.is_null()
            || internal != format as i32
            || (kind != gl::UNSIGNED_BYTE && kind != gl::UNSIGNED_SHORT_4_4_4_4)
        {
            return false;
        }
        // Validate shape/format before constructing a readable native slice.
        if !sources().enumerate().any(|(i, s)| {
            enabled(i, modes) && (s.4, s.5, s.6, s.7) == (width, height, format, kind)
        }) {
            return false;
        }
        let mut max_size = 0;
        gles.GetIntegerv(gl::MAX_TEXTURE_SIZE, &mut max_size);
        if max_size < width * 2 || max_size < height * 2 {
            return false;
        }
        let channels = if format == gl::RGB { 3 } else { 4 };
        // Bounded live textures: at most 128 MiB HD payload + 32 MiB fallback.
        // Decoded CPU buffers have a separate byte-bounded LRU.
        let size = width as usize * height as usize * channels;
        if self.originals.values().map(|o| o.width as usize * o.height as usize * if o.format == gl::RGB {3} else {4}).sum::<usize>() + size > 32 * 1024 * 1024 {
            log_no_panic!("world-hd budget fallback texture={texture}");
            return false;
        }
        let original = std::slice::from_raw_parts(
            pixels.cast::<u8>(),
            width as usize * height as usize * if kind == gl::UNSIGNED_SHORT_4_4_4_4 {2} else {channels},
        );
        // Compare bytes, never guest pointer identity. All partial writes, FBO
        // attachment, mipmap generation and deletion invalidate this record.
        if let Some(previous) = previous {
            if enabled(previous.source_index, modes)
                && (previous.width, previous.height, previous.format, previous.kind)
                    == (width, height, format, kind)
                && previous.bytes == original
            {
                self.originals.insert(texture, previous);
                log_no_panic!("world-hd duplicate skipped texture={texture}");
                return true;
            }
        }
        let digest = format!("{:x}", Sha1::digest(original));
        let Some(index) = sources().enumerate().position(|(i, s)| {
            s.0 == digest
                && (s.4, s.5, s.6, s.7) == (width, height, format, kind)
                && enabled(i, modes)
        }) else {
            return false;
        };
        let started = std::time::Instant::now();
        let mut cache_hit = true;
        let hd = if let Some(bytes) = self.cache.get(index) {
            Some(bytes)
        } else {
            cache_hit = false;
            self.cache.reserve(size * 4);
            match load(index) {
                Ok(bytes) => {
                    let bytes = Rc::new(bytes);
                    self.cache.insert(index, bytes.clone());
                    Some(bytes)
                }
                Err(error) => {
                    log_no_panic!("world-hd rejected {}: {error}", source(index).1);
                    None
                }
            }
        };
        let Some(hd) = hd else {
            return false;
        };
        self.originals.insert(
            texture,
            Original {
                source_index: index,
                bytes: original.to_vec(),
                width,
                height,
                format,
                kind,
            },
        );
        gles.TexImage2D(
            target,
            level,
            internal,
            width * 2,
            height * 2,
            border,
            format,
            gl::UNSIGNED_BYTE,
            hd.as_ptr().cast(),
        );
        log_no_panic!(
            "world-hd replaced {} texture={texture} original={width}x{height} physical={}x{} cache_hit={cache_hit} decode_upload_ms={:.2}",
            source(index).1,
            width * 2,
            height * 2,
            started.elapsed().as_secs_f64() * 1000.0
        );
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world_hd_layout::padded_rgb;
    #[test]
    fn flips_rows_and_preserves_padding() {
        let pixels = [1, 2, 3, 255, 4, 5, 6, 255];
        assert_eq!(
            padded_rgb(&pixels, 1, 2, 3).unwrap(),
            vec![4, 5, 6, 0, 0, 0, 0, 0, 0, 1, 2, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
        );
    }
    #[test]
    fn rejects_alpha_and_invalid_dimensions() {
        assert!(padded_rgb(&[1, 2, 3, 0], 1, 1, 2).is_none());
        assert!(padded_rgb(&[1, 2, 3, 255], 1, 1, 0).is_none());
        assert!(padded_rgb(&[], 1, 1, 2).is_none());
    }
    #[test]
    fn deleted_names_can_be_reused() {
        let mut state = State::default();
        state.blocked.insert(9);
        state.originals.insert(
            9,
            Original {
                source_index: 0,
                bytes: vec![0],
                width: 1,
                height: 1,
                format: gl::RGBA,
                kind: gl::UNSIGNED_BYTE,
            },
        );
        state.delete(&[9]);
        assert!(state.blocked.is_empty() && state.originals.is_empty());
    }
}
