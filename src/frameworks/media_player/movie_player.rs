/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! `MPMoviePlayerController` etc.

use crate::dyld::{ConstantExports, HostConstant};
use crate::frameworks::foundation::{ns_string, ns_url, NSInteger, NSTimeInterval};
use crate::frameworks::uikit::ui_device::UIDeviceOrientation;
use crate::objc::{
    id, msg, msg_class, nil, objc_classes, release, retain, todo_objc_setter, ClassExports,
    HostObject, NSZonePtr,
};
use crate::Environment;
use std::collections::VecDeque;
use std::time::{Duration, Instant};

#[cfg(target_os = "android")]
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(target_os = "android")]
const ANDROID_MOVIE_FILE_NAME: &str = "touchHLE_movie.mp4";
#[cfg(target_os = "android")]
const ANDROID_MOVIE_PLAY_REQUEST_FILE_NAME: &str = "touchHLE_movie_play.request";
#[cfg(target_os = "android")]
const ANDROID_MOVIE_STOP_REQUEST_FILE_NAME: &str = "touchHLE_movie_stop.request";
#[cfg(target_os = "android")]
static ANDROID_MOVIE_FINISHED: AtomicBool = AtomicBool::new(false);

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn Java_org_touchhle_android_MainActivity_nativeMovieFinished(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
) {
    ANDROID_MOVIE_FINISHED.store(true, Ordering::Release);
    log!("Movie diagnostic: Android completion received");
}

#[derive(Default)]
pub struct State {
    active_player: Option<id>,
    /// Various apps (e.g. Crash Bandicoot Nitro Kart 3D and Spore Origins)
    /// create or start a player and await some kind of notification, but can't
    /// handle it if that notification happens immediately. This queue lets us
    /// delay such notifications until the app next returns to the run loop,
    /// which seems to be late enough.
    pending_notifications: VecDeque<(&'static str, id, Instant)>,
}
impl State {
    fn get(env: &mut Environment) -> &mut Self {
        &mut env.framework_state.media_player.movie_player
    }
}

#[cfg(target_os = "android")]
fn play_movie_on_android(env: &mut Environment, this: id) -> bool {
    let url = env
        .objc
        .borrow::<MPMoviePlayerControllerHostObject>(this)
        .content_url;
    let guest_path = ns_url::to_rust_path(env, url).into_owned();
    let bytes = match env.fs.read(&guest_path) {
        Ok(bytes) => bytes,
        Err(()) => {
            log!("Could not read movie from guest path {:?}", guest_path);
            return false;
        }
    };
    let host_path = crate::paths::user_data_base_path().join(ANDROID_MOVIE_FILE_NAME);
    if let Err(error) = std::fs::write(&host_path, bytes) {
        log!("Could not stage movie at {}: {error}", host_path.display());
        return false;
    }

    let base_path = crate::paths::user_data_base_path();
    let stop_request_path = base_path.join(ANDROID_MOVIE_STOP_REQUEST_FILE_NAME);
    let _ = std::fs::remove_file(stop_request_path);
    let play_request_path = base_path.join(ANDROID_MOVIE_PLAY_REQUEST_FILE_NAME);
    ANDROID_MOVIE_FINISHED.store(false, Ordering::Release);
    if let Err(error) = std::fs::write(&play_request_path, []) {
        log!(
            "Could not request Android movie playback at {}: {error}",
            play_request_path.display()
        );
        return false;
    }
    true
}

#[cfg(target_os = "android")]
fn stop_movie_on_android() {
    let base_path = crate::paths::user_data_base_path();
    let play_request_path = base_path.join(ANDROID_MOVIE_PLAY_REQUEST_FILE_NAME);
    let _ = std::fs::remove_file(play_request_path);
    let stop_request_path = base_path.join(ANDROID_MOVIE_STOP_REQUEST_FILE_NAME);
    if let Err(error) = std::fs::write(&stop_request_path, []) {
        log!(
            "Could not request Android movie stop at {}: {error}",
            stop_request_path.display()
        );
    }
}

type MPMovieScalingMode = NSInteger;
type MPMovieControlStyle = NSInteger;

type MPMoviePlaybackState = NSInteger;
const MPMoviePlaybackStateStopped: MPMoviePlaybackState = 0;
const MPMoviePlaybackStatePlaying: MPMoviePlaybackState = 1;

// Values might not be correct, but as these are linked symbol constants, it
// shouldn't matter.
pub const MPMoviePlayerPlaybackDidFinishNotification: &str =
    "MPMoviePlayerPlaybackDidFinishNotification";
/// Apparently an undocumented, private API. Spore Origins uses it.
pub const MPMoviePlayerContentPreloadDidFinishNotification: &str =
    "MPMoviePlayerContentPreloadDidFinishNotification";
pub const MPMoviePlayerScalingModeDidChangeNotification: &str =
    "MPMoviePlayerScalingModeDidChangeNotification";
pub const MPMoviePlayerLoadStateDidChangeNotification: &str =
    "MPMoviePlayerLoadStateDidChangeNotification";
pub const MPMovieDurationAvailableNotification: &str = "MPMovieDurationAvailableNotification";
pub const MPMoviePlayerPlaybackStateDidChangeNotification: &str =
    "MPMoviePlayerPlaybackStateDidChangeNotification";
// TODO: More notifications?
const MPMoviePlayerPlaybackDidFinishReasonUserInfoKey: &str =
    "MPMoviePlayerPlaybackDidFinishReasonUserInfoKey";

/// `NSNotificationName` values and other constants.
pub const CONSTANTS: ConstantExports = &[
    (
        "_MPMoviePlayerPlaybackDidFinishNotification",
        HostConstant::NSString(MPMoviePlayerPlaybackDidFinishNotification),
    ),
    (
        "_MPMoviePlayerContentPreloadDidFinishNotification",
        HostConstant::NSString(MPMoviePlayerContentPreloadDidFinishNotification),
    ),
    (
        "_MPMoviePlayerScalingModeDidChangeNotification",
        HostConstant::NSString(MPMoviePlayerScalingModeDidChangeNotification),
    ),
    (
        "_MPMoviePlayerLoadStateDidChangeNotification",
        HostConstant::NSString(MPMoviePlayerLoadStateDidChangeNotification),
    ),
    (
        "_MPMovieDurationAvailableNotification",
        HostConstant::NSString(MPMovieDurationAvailableNotification),
    ),
    (
        "_MPMoviePlayerPlaybackStateDidChangeNotification",
        HostConstant::NSString(MPMoviePlayerPlaybackStateDidChangeNotification),
    ),
    (
        "_MPMoviePlayerPlaybackDidFinishReasonUserInfoKey",
        HostConstant::NSString(MPMoviePlayerPlaybackDidFinishReasonUserInfoKey),
    ),
];

struct MPMoviePlayerControllerHostObject {
    // NSURL *
    content_url: id,
    initial_playback_time: NSTimeInterval,
}
impl HostObject for MPMoviePlayerControllerHostObject {}

pub const CLASSES: ClassExports = objc_classes! {

(env, this, _cmd);

@implementation MPMoviePlayerController: NSObject

// TODO: actual playback

+ (id)allocWithZone:(NSZonePtr)_zone {
    let host_object = Box::new(MPMoviePlayerControllerHostObject {
        content_url: nil,
        initial_playback_time: -1.0,
    });
    env.objc.alloc_object(this, host_object, &mut env.mem)
}

- (id)initWithContentURL:(id)url { // NSURL*
    log!(
        "TODO: [(MPMoviePlayerController*){:?} initWithContentURL:{:?} ({:?})]",
        this,
        url,
        ns_url::to_rust_path(env, url),
    );

    retain(env, url);
    env.objc.borrow_mut::<MPMoviePlayerControllerHostObject>(this).content_url = url;

    // Act as if loading immediately completed (Spore Origins waits for this).
    State::get(env).pending_notifications.push_back(
        (MPMoviePlayerContentPreloadDidFinishNotification, this, Instant::now())
    );

    this
}

- (())dealloc {
    let url = env.objc.borrow::<MPMoviePlayerControllerHostObject>(this).content_url;
    release(env, url);

    env.objc.dealloc_object(this, &mut env.mem);
}

- (id)contentURL {
    env.objc.borrow::<MPMoviePlayerControllerHostObject>(this).content_url
}

- (NSTimeInterval)initialPlaybackTime {
    env.objc.borrow::<MPMoviePlayerControllerHostObject>(this).initial_playback_time
}
- (())setInitialPlaybackTime:(NSTimeInterval)time {
    // This property is for the next playback, not a seek of the current movie.
    // The iPad game's teardown restores the default sentinel (-1.0).
    env.objc.borrow_mut::<MPMoviePlayerControllerHostObject>(this).initial_playback_time = time;
    log!("Movie initial playback time: {time}");
    // TODO: apply non-default start times when staging host playback.
}

- (id)backgroundColor {
    msg_class![env; UIColor blackColor] // TODO
}
- (())setBackgroundColor:(id)color { // UIColor*
    todo_objc_setter!(this, color);
}

- (())setScalingMode:(MPMovieScalingMode)mode {
    todo_objc_setter!(this, mode);
}
- (())setUseApplicationAudioSession:(bool)use_session {
    todo_objc_setter!(this, use_session);
}
- (())setControlStyle:(MPMovieControlStyle)style {
    todo_objc_setter!(this, style);
}
- (())setFullscreen:(bool)fullsreen {
    todo_objc_setter!(this, fullsreen);
}

- (id)view {
    nil // TODO
}

- (MPMoviePlaybackState)playbackState {
    if env.framework_state.media_player.movie_player.active_player == Some(this) {
        MPMoviePlaybackStatePlaying
    } else {
        MPMoviePlaybackStateStopped
    }
}

// Apparently an undocumented, private API, but Spore Origins uses it.
- (())setMovieControlMode:(NSInteger)_mode {
    // As this is undocumented and we don't have real video playback yet, let's
    // ignore it.
}

// Another undocumented one! But some apps may still use it :/
// https://stackoverflow.com/a/1390079/2241008
- (())setOrientation:(UIDeviceOrientation)_orientation animated:(bool)_animated {

}

// MPMediaPlayback implementation
- (())play {
    log!("TODO: [(MPMoviePlayerController*){:?} play]", this);
    if let Some(old) = env.framework_state.media_player.movie_player.active_player {
        if old == this {
            return;
        }
        let _: () = msg![env; old stop];
    }
    assert!(env.framework_state.media_player.movie_player.active_player.is_none());
    // Movie player is retained by the runtime until it is stopped
    retain(env, this);
    env.framework_state.media_player.movie_player.active_player = Some(this);

    #[cfg(target_os = "android")]
    if play_movie_on_android(env, this) {
        return;
    }

    // Act as if playback immediately completed after 1 second
    // (various apps wait for this, such as BIA and Hero of Sparta).
    let notif = (MPMoviePlayerPlaybackDidFinishNotification, this, Instant::now().checked_add(Duration::from_millis(1000)).unwrap());
    for (name, obj, _) in &mut State::get(env).pending_notifications {
        // De-duplicate similar notifications. This can happen if app is calling
        // `play` twice on the same player object (case of NOVA2).
        if *name == MPMoviePlayerPlaybackDidFinishNotification && *obj == this {
            return;
        }
    }
    State::get(env).pending_notifications.push_back(notif);
}

- (())pause {
    log!("TODO: [(MPMoviePlayerController*){:?} pause]", this);
}

- (())stop {
    log!("TODO: [(MPMoviePlayerController*){:?} stop]", this);
    #[cfg(target_os = "android")]
    stop_movie_on_android();
    if env.framework_state.media_player.movie_player.active_player.is_some() {
        // Some applications (like NOVA2) may send 2 `stop` messages for each
        // 1 `play` message for the player. In that case, we want to release
        // the active player only once.
        assert!(this == env.framework_state.media_player.movie_player.active_player.take().unwrap());
        release(env, this);
    }
}

@end

@implementation MPMoviePlayerViewController: UIViewController

- (id)initWithContentURL:(id)url {
    log!(
        "TODO: [(MPMoviePlayerViewController*){:?} initWithContentURL:{:?} ({:?})] -> nil",
        this,
        url,
        ns_url::to_rust_path(env, url),
    );
    release(env, this);
    nil // TODO
}

@end

};

/// For use by `NSRunLoop` via [super::handle_players]: check movie players'
/// status, send notifications if necessary.
pub(super) fn handle_players(env: &mut Environment) {
    #[cfg(target_os = "android")]
    if ANDROID_MOVIE_FINISHED.swap(false, Ordering::AcqRel) {
        log!("Movie diagnostic: run loop consumed completion; active={:?}", State::get(env).active_player);
        if let Some(player) = State::get(env).active_player {
            let already_queued =
                State::get(env)
                    .pending_notifications
                    .iter()
                    .any(|(name, object, _)| {
                        *name == MPMoviePlayerPlaybackDidFinishNotification && *object == player
                    });
            if !already_queued {
                State::get(env).pending_notifications.push_back((
                    MPMoviePlayerPlaybackDidFinishNotification,
                    player,
                    Instant::now(),
                ));
            }
        }
    }

    let mut notifs_to_run = Vec::new();
    let pending_notifs = &mut State::get(env).pending_notifications;
    let mut i = 0;
    while i < pending_notifs.len() {
        let (name_str, object, time) = pending_notifs[i];
        if Instant::now() >= time {
            notifs_to_run.push((name_str, object));
            pending_notifs.swap_remove_back(i);
        } else {
            i += 1;
        }
    }
    for (name_str, object) in notifs_to_run {
        // Host-driven events need the same autorelease boundary as UIKit events.
        // Movie observers may autorelease their controller while handling finish;
        // delaying its dealloc also delays guest playback/scene cleanup.
        let pool: id = msg_class![env; NSAutoreleasePool new];
        log!("Movie diagnostic: dispatch {name_str} object={object:?}");
        let name = ns_string::get_static_str(env, name_str);
        let center: id = msg_class![env; NSNotificationCenter defaultCenter];
        // TODO: should there be some user info attached?
        let _: () = msg![env; center postNotificationName:name object:object];
        let _: () = msg![env; pool drain];
        log!("Movie diagnostic: notification returned object={object:?}");
    }
}
