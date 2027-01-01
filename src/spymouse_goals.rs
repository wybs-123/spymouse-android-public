// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. https://mozilla.org/MPL/2.0/.
//! Read-only original goal observations for an Android touch-through sidebar.
use crate::abi::{CallFromHost, GuestFunction};
use crate::mem::{ConstPtr, MutPtr, Ptr};
use crate::spymouse_goals_model::{evaluate, Condition, DisplayState, Goal, Snapshot};
use crate::Environment;
use std::time::{Duration, Instant};

const HUD: u32 = 0x0fd234;
const LEVEL_STATE: u32 = 0x5fa290;
const PREFIX: [u8; 8] = [0xf0, 0xb5, 0x03, 0xaf, 0x2d, 0xe9, 0x00, 0x0d];
const METRICS: [&str; 30] = [
    "",
    "cheese_pair",
    "cheese_triple",
    "cheese_twopair",
    "cheese_fourkind",
    "cheese_fullhouse",
    "cheese_straight",
    "cheese_flush",
    "",
    "path_started",
    "rehid_in_dark_area",
    "seen",
    "head_bump",
    "cheese_stolen",
    "shuriken_stuck",
    "",
    "used_pipe",
    "used_mousehole",
    "used_checkpoint",
    "used_switch",
    "hide_in_furniture",
    "used_teacup",
    "used_teacup",
    "used_chilli",
    "used_fish",
    "used_string",
    "used_balloon",
    "used_tv",
    "collapsible_platform_triggered",
    "poisoned",
];

#[derive(Default)]
pub struct State {
    render_original: Option<GuestFunction>,
    timer_original: Option<GuestFunction>,
    busy: bool,
    sampled: Option<Instant>,
    published: Option<Instant>,
    last_payload: String,
    level: Option<i32>,
    goals: [Option<Goal>; 3],
    texts: [String; 3],
}
fn guest(address: u32) -> GuestFunction {
    GuestFunction::from_addr_with_thumb_bit(address | 1)
}

// Restrict our optional observation to bounded, non-null guest spans. The
// emulator reserves the full 32-bit address space; absent data stays Unknown.
fn bytes(env: &Environment, address: u32, size: u32) -> Option<&[u8]> {
    if address < env.mem.null_segment_size() || address.checked_add(size).is_none() {
        return None;
    }
    Some(env.mem.bytes_at(ConstPtr::<u8>::from_bits(address), size))
}
fn word(env: &Environment, address: u32) -> Option<u32> {
    Some(u32::from_le_bytes(bytes(env, address, 4)?.try_into().ok()?))
}
fn integer(env: &Environment, address: u32) -> Option<i32> {
    word(env, address).map(|value| value as i32)
}
fn name(env: &Environment, address: u32) -> Option<&str> {
    let raw = bytes(env, address, 96)?;
    std::str::from_utf8(&raw[..raw.iter().position(|&c| c == 0)?]).ok()
}

fn historical_goals(env: &Environment, level: i32) -> [bool; 3] {
    let read = || -> Option<[bool; 3]> {
        let profile = word(env, 0x5fbee0)?;
        let count = integer(env, profile.checked_add(0x1e0)?)?;
        if !(1..=1024).contains(&count) || !(0..count).contains(&level) { return None; }
        let records = word(env, profile.checked_add(0x1e4)?)?;
        let record = records.checked_add(level as u32 * 0x168)?;
        let data = bytes(env, record, 0x168)?;
        Some(std::array::from_fn(|i| data[0x134 + 24 * i] != 0))
    };
    read().unwrap_or([false; 3])
}

// Keep the original formatter and clock. Only the in-game HUD caller loses
// its final :centiseconds suffix; results and achievement timing are untouched.
fn format_hud_time(env: &mut Environment, this: MutPtr<u8>, elapsed: i32) -> MutPtr<u8> {
    let hud = env.cpu.regs()[crate::cpu::Cpu::LR] == 0xfe2fb;
    let original = env.framework_state.spymouse_goals.timer_original.unwrap();
    let result: MutPtr<u8> = original.call_from_host(env, (this, elapsed));
    if hud && elapsed >= 0 {
        if let Some(buffer) = word(env, this.to_bits().saturating_add(8)) {
            // Original format is UTF-32 %02d:%02d:%02d; allow long minutes.
            for i in 0..24u32 {
                if word(env, buffer.saturating_add(i * 4)) == Some(0) {
                    if i >= 8 && word(env, buffer + (i - 3) * 4) == Some(':' as u32) {
                        env.mem.write(MutPtr::<u32>::from_bits(buffer + (i - 3) * 4), 0);
                    }
                    break;
                }
            }
        }
    }
    result
}

fn sample(env: &Environment, level: i32) -> ([Option<Goal>; 3], [Option<DisplayState>; 3]) {
    let mut goals = [None; 3];
    let mut display = [None; 3];
    let Some(profile) = word(env, 0x5fbee0).filter(|&p| p != 0) else {
        return (goals, display);
    };
    let Some(count) = integer(env, profile.saturating_add(0x1e0)) else {
        return (goals, display);
    };
    if !(1..=1024).contains(&count) || !(0..count).contains(&level) {
        return (goals, display);
    }
    let Some(records) = word(env, profile.saturating_add(0x1e4)) else {
        return (goals, display);
    };
    let Some(record) = records.checked_add(level as u32 * 0x168) else {
        return (goals, display);
    };
    if bytes(env, record, 0x168).is_none() {
        return (goals, display);
    }

    let mut snapshot = Snapshot {
        elapsed_ms: integer(env, LEVEL_STATE + 0x34),
        score: integer(env, LEVEL_STATE + 0x48),
        won: bytes(env, LEVEL_STATE + 0x19, 1).is_some_and(|v| v[0] != 0),
        disqualified: bytes(env, LEVEL_STATE + 0x57, 1).is_none_or(|v| v[0] != 0),
        metrics: [None; 30],
    };
    // MetricInfo's original COW string is at +0; current value is at +0x20.
    // Missing, negative or malformed counters are never silently treated as 0.
    if let Some(tracker) = word(env, 0x5fbf7c).filter(|&p| p != 0) {
        if let (Some(begin), Some(end)) = (
            word(env, tracker.saturating_add(4)),
            word(env, tracker.saturating_add(8)),
        ) {
            if let Some(span) = end
                .checked_sub(begin)
                .filter(|n| *n <= 512 * 0x24 && *n % 0x24 == 0)
            {
                if bytes(env, begin, span).is_some() {
                    for offset in (0..span).step_by(0x24) {
                        let item = begin + offset;
                        if let Some(key) = word(env, item).and_then(|p| name(env, p)) {
                            for (kind, expected) in METRICS.iter().enumerate() {
                                if !expected.is_empty() && key == *expected {
                                    snapshot.metrics[kind] =
                                        integer(env, item + 0x20).filter(|&v| v >= 0);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    for index in 0..3 {
        let at = record + 0x120 + index as u32 * 24;
        let kind = integer(env, at).unwrap_or(-1);
        if !(0..30).contains(&kind) {
            continue;
        }
        let second = integer(env, at + 4).unwrap_or(-1);
        let goal = Goal {
            first: Condition {
                kind,
                threshold: integer(env, at + 8).unwrap_or(-1),
            },
            second: (second != -1).then_some(Condition {
                kind: second,
                threshold: integer(env, at + 12).unwrap_or(-1),
            }),
        };
        goals[index] = Some(goal);
        display[index] = Some(evaluate(goal, &snapshot));
    }
    (goals, display)
}

fn pause_button(env: &Environment, this: MutPtr<u8>) -> Option<u32> {
    let button = word(env, this.to_bits().checked_add(0x57bdc)?)?;
    if button == 0
        || integer(env, button.checked_add(0x60)?) != Some(0)
        || bytes(env, button.checked_add(0x74)?, 1)?[0] != 0
        || bytes(env, button.checked_add(0x9c)?, 1)?[0] == 0
        || bytes(env, this.to_bits().checked_add(0x12f60)?, 1)?[0] == 0
    {
        return None;
    }
    Some(button)
}

pub(crate) fn goal_texts(env: &mut Environment, level: i32) -> [String; 3] {
    let mut result = std::array::from_fn(|_| String::new());
    let Some(profile) = word(env, 0x5fbee0).filter(|&v| v != 0) else {
        return result;
    };
    let Some(records) = word(env, profile + 0x1e4) else {
        return result;
    };
    // Profile records do not carry initialized localized IDs. Resolve them on
    // a private copy using the same original lookup used for goal information.
    // Never alter live profile records or completion flags.
    let original_records = records + level as u32 * 0x168 + 0x120;
    let copied = bytes(env, original_records, 72).unwrap().to_vec();
    let scratch: MutPtr<u8> = env.mem.alloc(72).cast();
    env.mem.bytes_at_mut(scratch, 72).copy_from_slice(&copied);
    let _: () = guest(0x1fee1c).call_from_host(env, (scratch,));
    for (index, text) in result.iter_mut().enumerate() {
        let at = scratch.to_bits() + index as u32 * 24;
        if !integer(env, at + 16).is_some_and(|v| (0..0x76b).contains(&v)) {
            continue;
        }
        // Despite the symbol name, ManagerStrings stores 32-bit code points:
        // loadLang 0x16cef8 writes each character with stride four.
        let ptr: ConstPtr<u8> =
            guest(0x1fec18).call_from_host(env, (ConstPtr::<u8>::from_bits(at),));
        if ptr.is_null() {
            continue;
        }
        let mut value = String::new();
        let mut terminated = false;
        for offset in (0..4096).step_by(4) {
            let Some(codepoint) = word(env, ptr.to_bits().saturating_add(offset)) else {
                break;
            };
            if codepoint == 0 {
                terminated = true;
                break;
            }
            let Some(character) = char::from_u32(codepoint) else {
                break;
            };
            value.push(character);
        }
        if terminated {
            *text = value.replace(['\t', '\r', '\n'], " ");
        }
    }
    env.mem.free(scratch.cast());
    result
}

fn publish(env: &mut Environment, payload: String) {
    let now = Instant::now();
    let state = &env.framework_state.spymouse_goals;
    if payload == state.last_payload
        && (payload.is_empty()
            || state
                .published
                .is_some_and(|at| now.duration_since(at) < Duration::from_millis(500)))
    {
        return;
    }
    let base = crate::paths::user_data_base_path();
    let temporary = base.join("touchHLE_goals.tmp");
    if let Err(error) = std::fs::write(&temporary, &payload)
        .and_then(|_| std::fs::rename(&temporary, base.join("touchHLE_goals.request")))
    {
        log!("Goal sidebar update failed: {error}");
        return;
    }
    let state = &mut env.framework_state.spymouse_goals;
    state.last_payload = payload;
    state.published = Some(now);
}

fn left_hud_visible(env: &Environment, this: MutPtr<u8>) -> bool {
    // Original hideHudItem/protractAllHudItems/retractAllHudItems use these
    // current/expanded Vec2Ds and signed animation timers. Read only.
    let base = this.to_bits();
    let read_float = |offset: u32| {
        base.checked_add(offset)
            .and_then(|at| word(env, at))
            .map(f32::from_bits)
            .unwrap_or(f32::NAN)
    };
    let current = std::array::from_fn(|i| {
        std::array::from_fn(|axis| read_float(0xb8 + i as u32 * 8 + axis as u32 * 4))
    });
    let expanded = std::array::from_fn(|i| {
        std::array::from_fn(|axis| read_float(0x100 + i as u32 * 8 + axis as u32 * 4))
    });
    let timers = std::array::from_fn(|i| {
        base.checked_add(0x118 + i as u32 * 4)
            .and_then(|at| integer(env, at))
            .unwrap_or(-1)
    });
    crate::spymouse_hud_visibility::visible(current, expanded, timers, read_float(0x137bc))
}

fn observe(env: &mut Environment, this: MutPtr<u8>) {
    // Visibility must not wait for the 10 Hz achievement sampler.
    if !left_hud_visible(env, this) {
        publish(env, String::new());
        return;
    }
    let now = Instant::now();
    if env
        .framework_state
        .spymouse_goals
        .sampled
        .is_some_and(|last| now.duration_since(last) < Duration::from_millis(100))
    {
        return;
    }
    env.framework_state.spymouse_goals.sampled = Some(now);
    let Some(engine) = word(env, 0x5fa060).filter(|&p| p != 0) else {
        publish(env, String::new());
        return;
    };
    let top: MutPtr<u8> = guest(0xf3080).call_from_host(env, (engine,));
    if top != this
        || integer(env, LEVEL_STATE + 0x14) != Some(0)
        || pause_button(env, this).is_none()
    {
        publish(env, String::new());
        return;
    }
    let Some(level) = integer(env, LEVEL_STATE + 4).filter(|&v| v >= 0) else {
        publish(env, String::new());
        return;
    };
    let (goals, display) = sample(env, level);
    // Re-read on every sample, including restarting the same level and
    // entering through paths other than the map preview. Never write saves.
    let historical = historical_goals(env, level);
    if goals.iter().all(Option::is_none) {
        publish(env, String::new());
        return;
    }
    if env.framework_state.spymouse_goals.level != Some(level)
        || env.framework_state.spymouse_goals.goals != goals
    {
        let texts = goal_texts(env, level);
        let state = &mut env.framework_state.spymouse_goals;
        state.level = Some(level);
        state.goals = goals;
        state.texts = texts;
    }
    let state = &env.framework_state.spymouse_goals;
    let mut fields = Vec::new();
    for index in 0..3 {
        let mark = if historical[index] && goals[index].is_some() { "H" } else { match display[index] {
            Some(DisplayState::Failed) => "F",
            Some(DisplayState::Achieved) => "A",
            Some(DisplayState::Pending) => "P",
            None => "-",
        }};
        fields.push(format!(
            "{mark}:{}",
            goals[index].map_or(-1, |g| g.first.kind)
        ));
        fields.push(if goals[index].is_none() {
            String::new()
        } else if state.texts[index].is_empty() {
            "要求暂不可用，请查看原版暂停页".to_owned()
        } else {
            state.texts[index].clone()
        });
    }
    publish(env, fields.join("\t"));
}

fn render(env: &mut Environment, this: MutPtr<u8>) {
    let original = env.framework_state.spymouse_goals.render_original.unwrap();
    if !env.framework_state.spymouse_goals.busy {
        env.framework_state.spymouse_goals.busy = true;
        observe(env, this);
        env.framework_state.spymouse_goals.busy = false;
    }
    let _: () = original.call_from_host(env, (this,));
}

fn jump(target: u32) -> [u8; 8] {
    let mut result = [0xdf, 0xf8, 0x00, 0xf0, 0, 0, 0, 0];
    result[4..].copy_from_slice(&target.to_le_bytes());
    result
}

pub fn install(env: &mut Environment) {
    if env.bundle.bundle_identifier() != "com.ea.spymouse.ipad.inc" {
        return;
    }
    if bytes(env, 0x1621f4, 4) != Some(&[0x01, 0x22, 0x00, 0xbf])
        || bytes(env, 0xfe19e, 4) != Some(&[0x00, 0xbf, 0x00, 0xbf])
        || bytes(env, HUD, 8) != Some(PREFIX.as_slice())
        || bytes(env, 0x1fee1c, 8) != Some(PREFIX.as_slice())
        || bytes(env, 0x1fec18, 8) != Some(&[0x80, 0xb5, 0x47, 0xf6, 0x22, 0x42, 0x6f, 0x46])
    {
        log!("Goal sidebar skipped: unsupported guest image");
        return;
    }
    let trampoline: MutPtr<u8> = env.mem.alloc(16).cast();
    env.mem.bytes_at_mut(trampoline, 8).copy_from_slice(&PREFIX);
    env.mem
        .bytes_at_mut(trampoline + 8, 8)
        .copy_from_slice(&jump(HUD + 9));
    env.framework_state.spymouse_goals.render_original = Some(guest(trampoline.to_bits()));
    let target = env.dyld.create_guest_function(
        &mut env.mem,
        "spy_passive_goals",
        &(render as fn(&mut Environment, _)),
    );
    env.mem
        .bytes_at_mut(Ptr::from_bits(HUD), 8)
        .copy_from_slice(&jump(target.addr_with_thumb_bit()));
    env.cpu.invalidate_cache_range(HUD, 8);
    log!("Installed text goal sidebar observer; original input untouched");
    let timer_prefix = [0xb0, 0xb5, 0x02, 0xaf, 0x81, 0xb0, 0x04, 0x46];
    if bytes(env, 0x21cdf8, 8) == Some(timer_prefix.as_slice()) {
        let trampoline: MutPtr<u8> = env.mem.alloc(16).cast();
        env.mem.bytes_at_mut(trampoline, 8).copy_from_slice(&timer_prefix);
        env.mem.bytes_at_mut(trampoline + 8, 8).copy_from_slice(&jump(0x21ce01));
        env.framework_state.spymouse_goals.timer_original = Some(guest(trampoline.to_bits()));
        let target = env.dyld.create_guest_function(&mut env.mem, "spy_hud_seconds",
            &(format_hud_time as fn(&mut Environment, _, _) -> _));
        env.mem.bytes_at_mut(MutPtr::from_bits(0x21cdf8), 8)
            .copy_from_slice(&jump(target.addr_with_thumb_bit()));
        env.cpu.invalidate_cache_range(0x21cdf8, 8);
    }
}
