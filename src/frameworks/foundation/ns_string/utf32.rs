/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! Strict UTF-32 decoding, independent of guest memory and Objective-C.
pub const UTF32: u32 = 0x8c000100;
pub const UTF32_BE: u32 = 0x98000100;
pub const UTF32_LE: u32 = 0x9c000100;

pub fn decode(bytes: &[u8], encoding: u32) -> Option<String> {
    if bytes.len() % 4 != 0 { return None; }
    let (big, bytes) = match encoding {
        UTF32_BE => (true, bytes),
        UTF32_LE => (false, bytes),
        UTF32 => match bytes {
            [0, 0, 0xfe, 0xff, tail @ ..] => (true, tail),
            [0xff, 0xfe, 0, 0, tail @ ..] => (false, tail),
            // The emulated iOS ARM guest is little endian, regardless of host.
            _ => (false, bytes),
        },
        _ => return None,
    };
    let mut result = String::new();
    for chunk in bytes.chunks_exact(4) {
        let value = if big {
            u32::from_be_bytes(chunk.try_into().ok()?)
        } else {
            u32::from_le_bytes(chunk.try_into().ok()?)
        };
        result.push(char::from_u32(value)?);
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn encode(text: &str, big: bool) -> Vec<u8> {
        text.chars().flat_map(|c| if big { (c as u32).to_be_bytes() } else { (c as u32).to_le_bytes() }).collect()
    }
    #[test]
    fn little_endian_prompt() {
        let text = "评价游戏？稍后再说！";
        assert_eq!(decode(&encode(text, false), UTF32_LE).as_deref(), Some(text));
    }
    #[test]
    fn supplementary_and_embedded_nul() {
        let text = "A\0鼠🧀𠀀";
        for (big, encoding) in [(false, UTF32_LE), (true, UTF32_BE)] {
            assert_eq!(decode(&encode(text, big), encoding).as_deref(), Some(text));
        }
    }
    #[test]
    fn generic_bom_and_guest_default() {
        for big in [true, false] {
            assert_eq!(decode(&encode("\u{feff}中文", big), UTF32).as_deref(), Some("中文"));
        }
        assert_eq!(decode(&encode("中文", false), UTF32).as_deref(), Some("中文"));
    }
    #[test]
    fn explicit_endian_preserves_feff_character() {
        assert_eq!(decode(&encode("\u{feff}A", false), UTF32_LE).as_deref(), Some("\u{feff}A"));
    }
    #[test]
    fn invalid_scalars_and_lengths() {
        for scalar in [0xd800u32, 0xdfff, 0x110000, u32::MAX] {
            assert_eq!(decode(&scalar.to_le_bytes(), UTF32_LE), None);
            assert_eq!(decode(&scalar.to_be_bytes(), UTF32_BE), None);
        }
        for size in [1, 2, 3, 5, 6, 7] { assert_eq!(decode(&vec![0; size], UTF32_LE), None); }
    }
    #[test]
    fn empty_and_boundaries() {
        assert_eq!(decode(&[], UTF32_LE), Some(String::new()));
        let text = "\u{d7ff}\u{e000}\u{10ffff}";
        assert_eq!(decode(&encode(text, false), UTF32_LE).as_deref(), Some(text));
        assert_eq!(decode(&[], 123), None);
    }
}
