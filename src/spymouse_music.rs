//! EOF adaptation for the original iPad background-track reader only.
//! The guest owns playlist selection, rewind, scene changes and pause.
pub fn packet_read_status(bundle: &str, lr: u32, callsite: &[u8], status: i32) -> i32 {
    // Do not change the general AudioFile EOF contract. This exact guest
    // callback checks status before packet count, so EOF otherwise discards
    // the final partial buffer and never reaches its built-in rewind branch.
    if status == -39
        && bundle == "com.ea.spymouse.ipad.inc"
        && lr == 0x153c2b
        && callsite == [0x2a,0xf3,0xa2,0xe9,0x00,0x28,0xb2,0xd0]
    {
        0
    } else {
        status
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const BUNDLE: &str = "com.ea.spymouse.ipad.inc";
    const CODE: &[u8] = &[0x2a,0xf3,0xa2,0xe9,0x00,0x28,0xb2,0xd0];
    #[test]
    fn settlement_plays_tail_but_does_not_rewind() {
        let path = "/game/res/sound/music/CM_Homes_Win.m4a";
        assert_eq!(track_read_status(BUNDLE, 0x153c2b, CODE, -39, Some(path), 4370), 0);
        assert_eq!(track_read_status(BUNDLE, 0x153c2b, CODE, -39, Some(path), 0), -39);
    }
    #[test]
    fn only_known_background_tracks_repeat() {
        for name in ["CM_Homes", "CM_Volcano", "CM_Menu_Loop", "CM_Menu1"] {
            let path = format!("/game/res/sound/music/{name}.m4a");
            assert_eq!(track_read_status(BUNDLE, 0x153c2b, CODE, -39, Some(&path), 0), 0);
        }
        for path in [None, Some("/game/res/sound/music/CM_IntroSting.m4a"), Some("/game/res/sound/music/CM_Volcano_Win.m4a"), Some("/other/CM_Homes.m4a")] {
            assert_eq!(track_read_status(BUNDLE, 0x153c2b, CODE, -39, path, 0), -39);
        }
    }
    #[test]
    fn music_eof_allows_guest_tail_and_rewind() {
        assert_eq!(packet_read_status(BUNDLE, 0x153c2b, CODE, -39), 0);
    }
    #[test]
    fn preserve_real_errors_and_success() {
        for status in [0, -50, -1] {
            assert_eq!(packet_read_status(BUNDLE, 0x153c2b, CODE, status), status);
        }
    }
    #[test]
    fn unrelated_audio_and_other_builds_keep_eof() {
        assert_eq!(packet_read_status("other", 0x153c2b, CODE, -39), -39);
        assert_eq!(packet_read_status(BUNDLE, 0x153c2d, CODE, -39), -39);
        assert_eq!(packet_read_status(BUNDLE, 0x153c2b, &[0;8], -39), -39);
    }
}

pub fn track_read_status(bundle: &str, lr: u32, callsite: &[u8], status: i32, path: Option<&str>, packets: u32) -> i32 {
    let normalized = packet_read_status(bundle, lr, callsite, status);
    if status != -39 || normalized != 0 { return normalized; }
    // Preserve the last partial buffer for every track. Only allow an empty
    // read to reach the guest's rewind branch for known original scene BGM.
    let background = path.and_then(|p| p.rsplit_once("/res/sound/music/"))
        .map(|(_, name)| matches!(name,
            "CM_Alleys.m4a" | "CM_Apartments.m4a" | "CM_Factories.m4a" |
            "CM_Haunted.m4a" | "CM_Homes.m4a" | "CM_Japan.m4a" |
            "CM_Jungle.m4a" | "CM_Urban.m4a" | "CM_Volcano.m4a" |
            "CM_Menu1.m4a" | "CM_Menu2.m4a" | "CM_Menu3.m4a" | "CM_Menu_Loop.m4a"))
        .unwrap_or(false);
    if packets > 0 || background { 0 } else { status }
}
