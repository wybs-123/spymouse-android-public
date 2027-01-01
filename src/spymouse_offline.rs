//! Narrow, byte-checked integration for the supplied iPad 1.1.1 executable.
//! No generic SDK fake-success responses and no online identity fabrication.
use crate::abi::{CallFromHost, GuestFunction};
use crate::dyld::HostFunction;
use crate::mem::{MutPtr, Ptr};
use crate::Environment;

#[derive(Default)]
pub struct State {
    help_original: Option<GuestFunction>,
    origin_init_original: Option<GuestFunction>,
}

fn request(name: &str, value: &str) {
    let base = crate::paths::user_data_base_path();
    let temp = base.join(format!("{name}.tmp"));
    if let Err(e) = std::fs::write(&temp, value).and_then(|_| std::fs::rename(&temp, base.join(name))) {
        log!("Offline UI request failed: {e}");
    }
}

fn help_event(env: &mut Environment, this: MutPtr<u8>, event: u32, item: MutPtr<u8>) {
    if event == 0 && !item.is_null() && env.mem.read::<u8, _>(this + 0xc5) == 0 {
        let item_id: u32 = env.mem.read((item + 0x60).cast());
        let page = match item_id {
            8 => Some("manual"),
            9 => Some("support"),
            0x0d4a68d0 => Some("more-games"),
            _ => None,
        };
        if let Some(page) = page {
            log!("Offline help: {page}, original item {item_id:#x}");
            request("touchHLE_offline_panel.request", page);
            return;
        }
    }
    let original = env.framework_state.spymouse_offline.help_original.unwrap();
    let _: () = original.call_from_host(env, (this, event, item));
}

fn origin_show(env: &mut Environment, this: MutPtr<u8>, position: u32, _interactive: bool) {
    // The original ButtonHide writes this same flag to zero. Only a decoration
    // is displayed: the substituted Origin SDK remains disabled.
    env.mem.write(this + 0x4e, 1u8);
    log!("Offline Origin decoration: position {position}");
    request("touchHLE_origin.request", "show");
}

fn origin_hide(_env: &mut Environment) {
    request("touchHLE_origin.request", "hide");
}

fn origin_init(env: &mut Environment, this: MutPtr<u8>) {
    let original = env.framework_state.spymouse_offline.origin_init_original.unwrap();
    let _: () = original.call_from_host(env, (this,));
    let _: () = GuestFunction::from_addr_with_thumb_bit(0x1d8459).call_from_host(env, (this, true));
}

fn news(_env: &mut Environment, _url: MutPtr<u8>, callback: u32, payload: u32) {
    // This is a static C++ method, not a method with a hidden `this`.
    // SceneFMNews passes null and naturally pops when the browser is inactive.
    log!("Offline News: remote request suppressed");
    if callback != 0 {
        let _: () = GuestFunction::from_addr_with_thumb_bit(callback)
            .call_from_host(_env, (payload,));
    }
}

fn jump(target: u32) -> [u8; 8] {
    let mut bytes = [0xdf, 0xf8, 0x00, 0xf0, 0, 0, 0, 0]; // ldr.w pc, [pc]
    bytes[4..].copy_from_slice(&target.to_le_bytes());
    bytes
}

fn rate_app(_env: &mut Environment, _this: MutPtr<u8>, _show: bool) {
    // Only SceneMenuMap::ShowRateApp, not general alerts or ShowPrompt.
    // Do not set the pending flag or modify rating timestamps/preferences.
    log!("Offline rating prompt suppressed");
}

pub fn install(env: &mut Environment) {
    if env.bundle.bundle_identifier() != "com.ea.spymouse.ipad.inc" { return; }
    // The test-only IPA builder verifies the complete original executable hash.
    // Its secret-gate patch also prevents enabling hooks in another IPA build.
    if env.mem.bytes_at(Ptr::<u8, false>::from_bits(0x1621f4), 4) != [0x01,0x22,0x00,0xbf] {
        log!("Offline integration not enabled for this guest image");
        return;
    }
    let prefix = [0xf0,0xb5,0x03,0xaf,0x2d,0xe9,0x00,0x0d];
    let hooks: [(u32, [u8;8], &str, HostFunction);6] = [
        (0x16310c,[0xb0,0xb5,0x02,0xaf,0x05,0x46,0x00,0x20],"spy_offline_rate_app", &(rate_app as fn(&mut Environment,_,_))),
        (0x1eaa1c,prefix,"spy_offline_help", &(help_event as fn(&mut Environment,_,_,_))),
        (0x27cf2c,prefix,"spy_offline_origin", &(origin_show as fn(&mut Environment,_,_,_))),
        (0x4c22c,[0x80,0xb5,0x00,0xaf,0x0f,0x4b,0x7b,0x44],"spy_offline_origin_hide", &(origin_hide as fn(&mut Environment))),
        (0x23d4a0,prefix,"spy_offline_news", &(news as fn(&mut Environment,_,_,_))),
        (0x283d9c,prefix,"spy_offline_status_init", &(origin_init as fn(&mut Environment,_))),
    ];
    // Validate every target before making any changes.
    for (address, expected, _, _) in &hooks {
        assert_eq!(env.mem.bytes_at(Ptr::<u8, false>::from_bits(*address),8),expected);
    }
    let trampoline: MutPtr<u8> = env.mem.alloc(16).cast();
    env.mem.bytes_at_mut(trampoline,8).copy_from_slice(&prefix);
    env.mem.bytes_at_mut(trampoline+8,8).copy_from_slice(&jump(0x1eaa25));
    env.framework_state.spymouse_offline.help_original =
        Some(GuestFunction::from_addr_with_thumb_bit(trampoline.to_bits() | 1));
    let trampoline: MutPtr<u8> = env.mem.alloc(16).cast();
    env.mem.bytes_at_mut(trampoline,8).copy_from_slice(&prefix);
    env.mem.bytes_at_mut(trampoline+8,8).copy_from_slice(&jump(0x283da5));
    env.framework_state.spymouse_offline.origin_init_original =
        Some(GuestFunction::from_addr_with_thumb_bit(trampoline.to_bits() | 1));
    for (address, _, name, handler) in hooks {
        let target = env.dyld.create_guest_function(&mut env.mem,name,handler);
        env.mem.bytes_at_mut(Ptr::from_bits(address),8)
            .copy_from_slice(&jump(target.addr_with_thumb_bit()));
        env.cpu.invalidate_cache_range(address,8);
    }
    log!("Installed byte-checked iPad offline UI integration");
}
