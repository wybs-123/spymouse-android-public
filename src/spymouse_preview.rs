//! Defer only the original map Play event. Preview never boots a level or writes profile data.
use crate::abi::{CallFromHost, GuestFunction};
use crate::mem::{ConstPtr, MutPtr};
use crate::Environment;

#[derive(Clone, Copy)]
struct Pending { scene: u32, item: u32, node: i32, level: i32, token: u64 }
#[derive(Default)]
pub struct State {
    event: Option<GuestFunction>, update: Option<GuestFunction>,
    pending: Option<Pending>, serial: u64,
}
fn word(env: &Environment, at: u32) -> u32 { env.mem.read(ConstPtr::<u32>::from_bits(at)) }
fn byte(env: &Environment, at: u32) -> u8 { env.mem.read(ConstPtr::<u8>::from_bits(at)) }
fn guest(at: u32) -> GuestFunction { GuestFunction::from_addr_with_thumb_bit(at | 1) }
fn level_title(env: &Environment, record: u32) -> String {
    // levelSortName at 0x222790 reads LevelInfo +0x14 and resolves it
    // through ManagerStrings (global 0x5fbed8), whose table is UTF-32.
    let id = word(env, record + 0x14);
    let manager = word(env, 0x5fbed8);
    if id >= 0x76b || manager < env.mem.null_segment_size() { return String::new(); }
    let ptr = word(env, manager + 4 + id * 4);
    if ptr < env.mem.null_segment_size() || ptr.checked_add(4096).is_none() { return String::new(); }
    let mut title = String::new();
    for offset in (0..4096).step_by(4) {
        let cp = word(env, ptr + offset);
        if cp == 0 { return title.replace(['\t','\r','\n'], " "); }
        let Some(c) = char::from_u32(cp) else { return String::new(); };
        title.push(c);
    }
    String::new()
}
fn selected(env: &Environment, scene: u32) -> Option<(i32, i32, u32)> {
    let node = word(env, scene + 0x159c0) as i32;
    if !(0..32).contains(&node) { return None; }
    let id = word(env, scene + node as u32 * 0x884 + 0x25c);
    let profile = word(env, 0x5fbee0);
    if profile == 0 { return None; }
    let count = word(env, profile + 0x1e0);
    let records = word(env, profile + 0x1e4);
    if !(1..=1024).contains(&count) || records < env.mem.null_segment_size()
        || records.checked_add(count * 0x168).is_none() { return None; }
    (0..count).find_map(|level| {
        let record = records + level * 0x168;
        (word(env, record) == id).then_some((node, level as i32, record))
    })
}
fn write_request(payload: &str) -> std::io::Result<()> {
    let base = crate::paths::user_data_base_path();
    let temp = base.join("touchHLE_preview.tmp");
    std::fs::write(&temp, payload)?;
    std::fs::rename(temp, base.join("touchHLE_preview.request"))
}
fn event(env: &mut Environment, this: MutPtr<u8>, kind: u32, item: MutPtr<u8>) {
    if env.framework_state.spymouse_preview.pending.is_some() { return; }
    let scene = this.to_bits();
    if kind == 0 && !item.is_null() && word(env, item.to_bits() + 0x60) == 1
        && byte(env, item.to_bits() + 0x74) == 0 && byte(env, item.to_bits() + 0x9c) != 0
        && word(env, scene + 0x1113c) == u32::MAX && word(env, scene + 0x1545c) != 6
    {
        if let Some((node, level, record)) = selected(env, scene) {
            // Original map rendering at 0x15ea8c selects boss atlas cells 4/5
            // for kind 1. Do not infer the kind from a misleading symbol name
            // (isBossDefeated checks kind 2) or from missing achievement text.
            let record_kind = word(env, record + 0x3c);
            let boss = record_kind == 1;
            let texts = if boss { Default::default() } else {
                crate::spymouse_goals::goal_texts(env, level)
            };
            env.framework_state.spymouse_preview.serial += 1;
            let token = env.framework_state.spymouse_preview.serial;
            let mut fields = vec![token.to_string()];
            for (i, text) in texts.iter().enumerate() {
                let at = record + 0x120 + i as u32 * 24;
                let goal = word(env, at) as i32;
                let achieved = byte(env, at + 20) != 0;
                fields.push(format!("{}:{}", if achieved { "A" } else { "P" }, goal));
                fields.push(if (0..30).contains(&goal) { text.clone() } else { String::new() });
            }
            fields.push(if boss { "B" } else { "N" }.to_string());
            fields.push(level_title(env, record));
            if write_request(&fields.join("\t")).is_ok() {
                env.framework_state.spymouse_preview.pending = Some(Pending { scene, item:item.to_bits(), node, level, token });
                log!("Goal preview v8 opened: level {level}, node {node}, token {token}, record kind {record_kind}, boss {boss}; no level boot");
                return;
            }
        }
    }
    let original = env.framework_state.spymouse_preview.event.unwrap();
    let _: () = original.call_from_host(env, (this, kind, item));
}
fn update(env: &mut Environment, this: MutPtr<u8>, delta: i32) {
    if let Some(pending) = env.framework_state.spymouse_preview.pending {
        let path = crate::paths::user_data_base_path().join("touchHLE_preview.reply");
        if let Ok(reply) = std::fs::read_to_string(&path) {
            let _ = std::fs::remove_file(path);
            let reply = reply.trim();
            let audible = reply.ends_with("\tsound");
            let action = reply.strip_suffix("\tsound").unwrap_or(reply);
            let start = action == format!("{}\tstart", pending.token);
            let cancel = action == format!("{}\tcancel", pending.token);
            if start || cancel {
                env.framework_state.spymouse_preview.pending = None;
                if audible && this.to_bits() == pending.scene {
                    play_preview_click(env, pending.item);
                }
                if start && this.to_bits() == pending.scene
                    && selected(env, pending.scene).is_some_and(|(node, level, _)| node == pending.node && level == pending.level)
                {
                    let original = env.framework_state.spymouse_preview.event.unwrap();
                    let _: () = original.call_from_host(env, (this, 0u32, MutPtr::<u8>::from_bits(pending.item)));
                    log!("Goal preview accepted: level {}; original Play event resumed", pending.level);
                } else { log!("Goal preview cancelled; no level boot"); }
            }
        }
        if env.framework_state.spymouse_preview.pending.is_some() { return; }
    }
    let original = env.framework_state.spymouse_preview.update.unwrap();
    let _: () = original.call_from_host(env, (this, delta));
}
fn play_preview_click(env: &mut Environment, item: u32) {
    // Mirror GuiButton::mouseEvent 0x1d74b2..0x1d74ee, not its scene event.
    // Original scene Play is resumed below without re-running mouseEvent,
    // so this does not duplicate the click. ManagerSound retains SFX settings.
    let sound = word(env, item + 0x94) as i32;
    if sound == -2 { return; }
    let sound = if sound == -1 { word(env, 0x5f1600) as i32 } else { sound };
    let slot = word(env, 0x5669b4);
    if slot < env.mem.null_segment_size() { return; }
    let manager = word(env, slot);
    if manager < env.mem.null_segment_size() { return; }
    let _: () = guest(0x136908).call_from_host(env, (MutPtr::<u8>::from_bits(manager), sound, false));
}
fn jump(at: u32) -> [u8;8] {
    let mut code = [0xdf,0xf8,0,0xf0,0,0,0,0]; code[4..].copy_from_slice(&at.to_le_bytes()); code
}
pub fn install(env: &mut Environment) {
    if env.bundle.bundle_identifier() != "com.ea.spymouse.ipad.inc" { return; }
    if env.mem.bytes_at(ConstPtr::<u8>::from_bits(0x1d74ee),4) != [0x5f,0xf7,0x0b,0xfa] { return; }
    let prefix = [0xf0,0xb5,0x03,0xaf,0x2d,0xe9,0x00,0x0d];
    for at in [0x15baf8, 0x15c0c4] {
        if env.mem.bytes_at(ConstPtr::<u8>::from_bits(at),8) != prefix { return; }
    }
    if env.mem.bytes_at(ConstPtr::<u8>::from_bits(0x1621f4),4) != [1,0x22,0,0xbf] { return; }
    for (at, is_event) in [(0x15baf8,true),(0x15c0c4,false)] {
        let trampoline: MutPtr<u8> = env.mem.alloc(16).cast();
        env.mem.bytes_at_mut(trampoline,8).copy_from_slice(&prefix);
        env.mem.bytes_at_mut(trampoline+8,8).copy_from_slice(&jump(at+9));
        let target = if is_event {
            env.framework_state.spymouse_preview.event = Some(guest(trampoline.to_bits()));
            env.dyld.create_guest_function(&mut env.mem,"spy_preview_event", &(event as fn(&mut Environment,_,_,_)))
        } else {
            env.framework_state.spymouse_preview.update = Some(guest(trampoline.to_bits()));
            env.dyld.create_guest_function(&mut env.mem,"spy_preview_update", &(update as fn(&mut Environment,_,_)))
        };
        env.mem.bytes_at_mut(MutPtr::from_bits(at),8).copy_from_slice(&jump(target.addr_with_thumb_bit()));
        env.cpu.invalidate_cache_range(at,8);
    }
    log!("Installed map Play achievement preview hooks");
}
