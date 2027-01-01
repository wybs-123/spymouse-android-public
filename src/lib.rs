/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! touchHLE is a high-level emulator (HLE) for early iOS apps.
//!
//! In various places, the terms "guest" and "host" are used to distinguish
//! between the emulated application (the "guest") and the emulator itself (the
//! "host"), and more generally, their different environments.
//! For example:
//! - The guest is a 32-bit application, so a "guest pointer" is 32 bits.
//! - The host is a 64-bit application, so a "host pointer" is 64 bits.
//! - The guest can only directly access "guest memory".
//! - The host can access both "guest memory" and "host memory".
//! - A "guest function" is emulated Arm code, usually from the app binary.
//! - A "host function" is a Rust function that is part of this emulator.

// Allow the crate to have a non-snake-case name (touchHLE).
// This also allows items in the crate to have non-snake-case names.
#![allow(non_snake_case)]
// The documentation for this crate is intended to include private items.
// rustdoc complains about some public macros that link to private items, but
// we're forced to make those macros public by the weird macro scoping rules,
// so this warning is unhelpful.
#![allow(rustdoc::private_intra_doc_links)]

#[macro_use]
mod log;
mod abi;
mod audio;
mod bundle;
mod cpu;
mod debug;
mod dyld;
mod environment;
mod font;
mod frame_pacing;
mod texture_reuse;
mod texture_trace;
mod world_hd;
mod world_hd_cache;
mod world_hd_layout;
mod frame_timing;
mod present_trace;
mod present_trace_runtime;
mod present_route;
mod frameworks;
mod fs;
mod gdb;
mod gles;
mod image;
mod libc;
mod licenses;
mod mach_o;
mod matrix;
mod mem;
mod objc;
mod options;
mod paths;
mod stack;
mod spymouse_offline;
mod spymouse_music;
mod spymouse_goals;
mod spymouse_preview;
mod spymouse_goals_layout;
mod spymouse_hud_visibility;
mod spymouse_goals_model;
mod window;
mod window_lifecycle;

// Environment is used very frequently used and used to be in this module, so
// it is re-exported to avoid having to update lots of imports. The other things
// probably shouldn't be, but they need a new home (TODO).
// Unlike its siblings, this module should be considered private and only used
// via re-exports.
use environment::{Environment, MutexId, MutexType, ThreadId, PTHREAD_MUTEX_DEFAULT};

use std::path::{Component, Path, PathBuf};

pub use touchHLE_version::*;

const ANDROID_SPYMOUSE_IPA_NAME: &str = "iPad.ipa";
const ANDROID_SPYMOUSE_BUNDLE_PREFIX: &str = "Payload/SpyMouseHD.app/";
const ANDROID_SPYMOUSE_APP_NAME: &str = "SpyMouseHD.app";
const ANDROID_SPYMOUSE_EXECUTABLE_NAME: &str = "SpyMouseHD";

fn is_safe_archive_relative_path(path: &Path) -> bool {
    path.components()
        .all(|component| matches!(component, Component::Normal(_)))
}

#[cfg(target_os = "android")]
fn prepare_android_spymouse_app() -> Result<Option<PathBuf>, String> {
    use std::io::Write;

    const CACHE_MARKER: &str = ".touchhle-ipa-source";

    let apps_dir = paths::user_data_base_path().join(paths::APPS_DIR);
    let ipa_path = apps_dir.join(ANDROID_SPYMOUSE_IPA_NAME);
    if !ipa_path.is_file() {
        return Ok(None);
    }

    let metadata = ipa_path
        .metadata()
        .map_err(|error| format!("Could not inspect SpyMouse IPA: {error}"))?;
    let modified = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |duration| duration.as_secs());
    let source_key = format!("{}:{modified}", metadata.len());

    let app_path = apps_dir.join(ANDROID_SPYMOUSE_APP_NAME);
    let marker_path = app_path.join(CACHE_MARKER);
    if app_path.join(ANDROID_SPYMOUSE_EXECUTABLE_NAME).is_file()
        && std::fs::read_to_string(&marker_path).is_ok_and(|key| key == source_key)
    {
        echo!("Using cached extracted SpyMouse resources.");
        return Ok(Some(app_path));
    }

    let temporary_path = apps_dir.join(format!("{}.extracting", ANDROID_SPYMOUSE_APP_NAME));
    if temporary_path.exists() {
        std::fs::remove_dir_all(&temporary_path)
            .map_err(|error| format!("Could not remove stale resource cache: {error}"))?;
    }
    std::fs::create_dir_all(&temporary_path)
        .map_err(|error| format!("Could not create resource cache: {error}"))?;

    let ipa_file = std::fs::File::open(&ipa_path)
        .map_err(|error| format!("Could not open SpyMouse IPA: {error}"))?;
    let mut archive = zip::ZipArchive::new(ipa_file)
        .map_err(|error| format!("Could not read SpyMouse IPA: {error}"))?;
    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .map_err(|error| format!("Could not read IPA entry {index}: {error}"))?;
        let Some(relative_name) = entry.name().strip_prefix(ANDROID_SPYMOUSE_BUNDLE_PREFIX) else {
            continue;
        };
        if relative_name.is_empty() {
            continue;
        }
        let relative_path = Path::new(relative_name);
        if !is_safe_archive_relative_path(relative_path) {
            return Err(format!("Unsafe path in SpyMouse IPA: {relative_name:?}"));
        }
        let output_path = temporary_path.join(relative_path);
        if entry.is_dir() {
            std::fs::create_dir_all(&output_path)
                .map_err(|error| format!("Could not create cached directory: {error}"))?;
            continue;
        }
        if let Some(parent) = output_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| format!("Could not create cached directory: {error}"))?;
        }
        let mut output = std::fs::File::create(&output_path)
            .map_err(|error| format!("Could not create cached resource: {error}"))?;
        std::io::copy(&mut entry, &mut output)
            .map_err(|error| format!("Could not extract cached resource: {error}"))?;
    }

    let mut marker = std::fs::File::create(temporary_path.join(CACHE_MARKER))
        .map_err(|error| format!("Could not create resource cache marker: {error}"))?;
    marker
        .write_all(source_key.as_bytes())
        .map_err(|error| format!("Could not write resource cache marker: {error}"))?;

    if app_path.exists() {
        std::fs::remove_dir_all(&app_path)
            .map_err(|error| format!("Could not replace old resource cache: {error}"))?;
    }
    std::fs::rename(&temporary_path, &app_path)
        .map_err(|error| format!("Could not finalize resource cache: {error}"))?;
    echo!("Extracted SpyMouse resources for faster scene loading.");
    Ok(Some(app_path))
}

/// This is the true entry point on Android (SDLActivity calls it after
/// initialization). On other platforms the true entry point is in src/bin.rs.
#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn SDL_main(
    _argc: std::ffi::c_int,
    _argv: *const *const std::ffi::c_char,
) -> std::ffi::c_int {
    // Rust's default panic handler prints to stderr, but on Android that just
    // gets discarded, so we set a custom hook to make debugging easier.
    std::panic::set_hook(Box::new(|info| {
        let payload = if let Some(s) = info.payload().downcast_ref::<&str>() {
            s
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s
        } else {
            "(non-string payload)"
        };
        if let Some(location) = info.location() {
            echo!("Panic at {}: {}", location, payload);
        } else {
            echo!("Panic: {}", payload);
        }
    }));

    // Cache the IPA as an extracted .app once, then read scene assets directly
    // instead of repeatedly decompressing thousands of ZIP entries.
    let app_path = match prepare_android_spymouse_app() {
        Ok(Some(path)) => Some(path),
        Ok(None) => None,
        Err(error) => {
            echo!("Could not prepare fast SpyMouse resource cache: {error}");
            let ipa_path = paths::user_data_base_path()
                .join(paths::APPS_DIR)
                .join(ANDROID_SPYMOUSE_IPA_NAME);
            ipa_path.is_file().then_some(ipa_path)
        }
    };
    let args = if let Some(app_path) = app_path {
        vec![
            String::new(),
            app_path.to_string_lossy().into_owned(),
            "--preferred-languages=zh-Hans".to_string(),
        ]
    } else {
        vec![String::new(), "--preferred-languages=zh-Hans".to_string()]
    };
    match main(args.into_iter()) {
        Ok(_) => echo!("touchHLE finished"),
        Err(e) => echo!("touchHLE errored: {e:?}"),
    }
    0
}

#[cfg(test)]
mod android_spymouse_tests {
    use super::*;

    #[test]
    fn android_uses_the_ipad_hd_bundle() {
        assert_eq!(ANDROID_SPYMOUSE_IPA_NAME, "iPad.ipa");
        assert_eq!(ANDROID_SPYMOUSE_BUNDLE_PREFIX, "Payload/SpyMouseHD.app/");
        assert_eq!(ANDROID_SPYMOUSE_APP_NAME, "SpyMouseHD.app");
        assert_eq!(ANDROID_SPYMOUSE_EXECUTABLE_NAME, "SpyMouseHD");
    }

    #[test]
    fn resource_cache_rejects_archive_path_traversal() {
        assert!(is_safe_archive_relative_path(Path::new(
            "res/map1/chunk.png"
        )));
        assert!(!is_safe_archive_relative_path(Path::new("../outside")));
        assert!(!is_safe_archive_relative_path(Path::new("/absolute")));
    }
}

const USAGE: &str = "\
Usage:
    touchHLE [PATH] [OPTIONS]

PATH should be a path to a .app bundle or .ipa file.

If no app path or special option is specified, a GUI app picker is displayed.

Special options:
    --help
        Display this help text.

    --copyright
        Display copyright, authorship and license information.

    --info
        Print basic information about the app bundle without running the app.
";

pub fn main<T: Iterator<Item = String>>(mut args: T) -> Result<(), String> {
    echo!(
        "touchHLE {}{}{} — https://touchhle.org/",
        branding(),
        if branding().is_empty() { "" } else { " " },
        VERSION,
    );
    if GITHUB_RUN_ID.is_some() && !branding().is_empty() {
        echo!(
            "Built from branch {:?} of {:?} by GitHub Actions workflow run {}/{}/actions/runs/{}.",
            GITHUB_REF_NAME.unwrap(),
            GITHUB_REPOSITORY.unwrap(),
            GITHUB_SERVER_URL.unwrap(),
            GITHUB_REPOSITORY.unwrap(),
            GITHUB_RUN_ID.unwrap()
        );
    }
    echo!();

    {
        let base_path = paths::user_data_base_path();
        log!("Base path for touchHLE files: {}", base_path.display());
        paths::prepopulate_user_data_dir();
    }

    let _ = args.next().unwrap(); // skip argv[0]

    let mut bundle_path: Option<PathBuf> = None;
    let mut just_info = false;
    let mut option_args = Vec::new();
    let mut options = options::Options::default();
    let mut app_args = None::<Vec<String>>;

    for arg in args {
        if let Some(ref mut app_args) = app_args {
            app_args.push(arg);
        } else if arg == "--args" {
            app_args = Some(Vec::new());
        } else if arg == "--help" {
            echo!("{}", USAGE);
            echo!("{}", options::OPTIONS_HELP);
            return Ok(());
        } else if arg == "--copyright" {
            echo!("{}", licenses::get_text());
            return Ok(());
        } else if arg == "--info" {
            just_info = true;
        // Parse an option and store a backup in option_args so that we can
        // reapply them after file options are loaded. This ensures that
        // command line options take precedence over file options.
        } else if options.parse_argument(&arg)? {
            option_args.push(arg);
        } else if bundle_path.is_none() {
            bundle_path = Some(PathBuf::from(arg));
        } else {
            echo!("{}", USAGE);
            echo!("{}", options::OPTIONS_HELP);
            return Err(format!("Unexpected argument: {arg:?}"));
        }
    }

    if options.dumping_options.symbols {
        let mut file = std::fs::File::create(&options.dumping_file).map_err(|e| e.to_string())?;
        dyld::Dyld::dump_host_symbols(&mut file).unwrap();
        return Ok(());
    }

    let bundle_path = if let Some(bundle_path) = bundle_path {
        bundle_path
    } else {
        let mut options = options::Options::default();
        // Apply command-line options only (no app-specific options apply)
        for option_arg in &option_args {
            let parse_result = options.parse_argument(option_arg);
            assert!(parse_result == Ok(true));
        }
        if options.headless {
            return Err(
                "No app specified. Use the --help flag to see command-line usage.".to_string(),
            );
        }
        echo!(
            "No app specified, opening app picker. Use the --help flag to see command-line usage."
        );
        let (bundle_path, mut extra_options) = environment::app_picker::app_picker(options)?;
        option_args.append(&mut extra_options);
        bundle_path
    };

    // When PowerShell does tab-completion on a directory, for some reason it
    // expands it to `'..\My Bundle.app\'` and that trailing \ seems to
    // get interpreted as escaping a double quotation mark?
    #[cfg(windows)]
    if let Some(fixed) = bundle_path.to_str().and_then(|s| s.strip_suffix('"')) {
        log!("Warning: The bundle path has a trailing quotation mark! This often happens accidentally on Windows when tab-completing, because '\\\"' gets interpreted by Rust in the wrong way. Did you meant to write {:?}?", fixed);
    }

    let bundle_data = fs::BundleData::open_any(&bundle_path)
        .map_err(|e| format!("Could not open app bundle: {e}"))?;
    let (bundle, fs) = match bundle::Bundle::new_bundle_and_fs_from_host_path(
        bundle_data,
        /* read_only_mode: */ false,
    ) {
        Ok(bundle) => bundle,
        Err(err) => {
            return Err(format!("Application bundle error: {err}. Check that the path is to an .app directory or an .ipa file."));
        }
    };

    let app_id = bundle.bundle_identifier();
    let minimum_os_version = bundle.minimum_os_version();
    let required_device_capabilities = bundle.required_device_capabilities();
    let device_family = bundle.device_family_array();

    echo!("App bundle info:");
    echo!("- Display name: {}", bundle.display_name());
    echo!("- Version: {}", bundle.bundle_version());
    echo!("- Identifier: {}", app_id);
    if let Some(canonical_name) = bundle.canonical_bundle_name() {
        echo!("- Internal name (canonical): {}.app", canonical_name);
    } else {
        echo!("- Internal name (from FS): {}.app", bundle.bundle_name());
    }
    echo!(
        "- Minimum OS version: {}",
        minimum_os_version.unwrap_or("(not specified)")
    );
    echo!(
        "- Required device capabilities: {}",
        if !required_device_capabilities.is_empty() {
            required_device_capabilities.join(", ")
        } else {
            "(not specified)".to_string()
        }
    );
    echo!(
        "- Device family: {}",
        if !device_family.is_empty() {
            device_family
                .iter()
                .map(|x| x.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        } else {
            "(not specified)".to_string()
        }
    );
    echo!();

    if let Some(version) = minimum_os_version {
        let (major, minor_etc) = version.split_once('.').unwrap();
        let minor = minor_etc
            .split_once('.')
            .map_or(minor_etc, |(minor, _etc)| minor);
        let major: u32 = major.parse().unwrap();
        let minor: u32 = minor.parse().unwrap();
        if major > 4 || (major == 4 && minor > 0) {
            echo!("Warning: app requires OS version {}. Only apps for iOS 4.0 and earlier are currently supported.", version);
        }
    }

    if required_device_capabilities.contains(&"opengles-2")
        || required_device_capabilities.contains(&"opengles-3")
    {
        echo!("Warning: app requires OpenGL ES 2.0+ support. Only OpenGL ES 1.1 is currently supported.");
    }

    if just_info {
        return Ok(());
    }

    // Apply options from files
    fn apply_options<F: std::io::Read, P: std::fmt::Display>(
        file: F,
        path: P,
        options: &mut options::Options,
        app_id: &str,
    ) -> Result<(), String> {
        match options::get_options_from_file(file, app_id) {
            Ok(Some(options_string)) => {
                echo!(
                    "Using options from {} for this app: {}",
                    path,
                    options_string
                );
                for option_arg in options_string.split_ascii_whitespace() {
                    match options.parse_argument(option_arg) {
                        Ok(true) => (),
                        Ok(false) => return Err(format!("Unknown option {option_arg:?}")),
                        Err(err) => return Err(format!("Invalid option {option_arg:?}: {err}")),
                    }
                }
            }
            Ok(None) => {
                echo!("No options found for this app in {}", path);
            }
            Err(e) => {
                echo!("Warning: {}", e);
            }
        }
        Ok(())
    }
    let default_options_path = paths::DEFAULT_OPTIONS_FILE;
    match paths::ResourceFile::open(default_options_path) {
        Ok(mut file) => apply_options(file.get(), default_options_path, &mut options, app_id)?,
        Err(err) => echo!("Warning: Could not open {}: {}", default_options_path, err),
    }
    let user_options_path = paths::user_data_base_path().join(paths::USER_OPTIONS_FILE);
    match std::fs::File::open(&user_options_path) {
        Ok(file) => apply_options(file, user_options_path.display(), &mut options, app_id)?,
        Err(err) => echo!(
            "Warning: Could not open {}: {}",
            user_options_path.display(),
            err
        ),
    }
    echo!();

    // Apply command-line options
    for option_arg in option_args {
        let parse_result = options.parse_argument(&option_arg);
        assert!(parse_result == Ok(true));
    }

    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        Environment::new(bundle, fs, options.clone(), app_args.unwrap_or_default())
    }));
    let env = match res {
        Ok(ret) => match ret {
            Ok(env) => env,
            Err(e) => {
                if options.popup_errors {
                    window::show_error_messagebox(None, e.as_str());
                }
                return Err(e);
            }
        },
        Err(e) => {
            if options.popup_errors {
                let error_string = if let Some(s) = e.downcast_ref::<&str>() {
                    s
                } else if let Some(s) = e.downcast_ref::<String>() {
                    s
                } else {
                    "(non-string payload)"
                };
                window::show_error_messagebox(None, error_string);
            }
            std::panic::resume_unwind(e)
        }
    };
    env.run();
    Ok(())
}
