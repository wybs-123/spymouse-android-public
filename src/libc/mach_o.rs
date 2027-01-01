/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! `Mach-O` related functions.

use crate::dyld::{export_c_func, FunctionExports};
use crate::mem::{GuestUSize, MutPtr};
use crate::Environment;

/// Returns the path of the running guest executable.
///
/// This follows the buffer contract from <mach-o/dyld.h>: `buf_size` is an
/// in/out value, includes the trailing NUL, and is updated with the required
/// size when the supplied buffer is too small.
#[allow(non_snake_case)]
fn _NSGetExecutablePath(env: &mut Environment, buf: MutPtr<u8>, buf_size: MutPtr<u32>) -> i32 {
    assert!(!buf_size.is_null());

    let executable_path = env.bundle.executable_path();
    let path_bytes = executable_path.as_str().as_bytes();
    let required_size: GuestUSize = path_bytes.len().try_into().unwrap();
    let required_size = required_size.checked_add(1).unwrap();

    if buf.is_null() || env.mem.read(buf_size) < required_size {
        env.mem.write(buf_size, required_size);
        return -1;
    }

    env.mem
        .bytes_at_mut(buf, required_size - 1)
        .copy_from_slice(path_bytes);
    env.mem.write(buf + (required_size - 1), b'\0');
    env.mem.write(buf_size, required_size);
    0
}

fn get_end(env: &mut Environment) -> u32 {
    // Assume app binary is the first.
    // From https://www.manpagez.com/man/3/get_end/
    // `In a Mach-O file <...> get_end returns the first address after
    // the last segment in the executable`
    // It was confirmed on a real device with the TestApp binary.
    env.bins[0].last_segment_end
}

fn get_etext(env: &mut Environment) -> u32 {
    // Assume app binary is the first.
    let app_sections = &env.bins[0].sections;
    assert_eq!(
        app_sections
            .iter()
            .filter(|s| s.name.to_uppercase() == "__TEXT")
            .count(),
        1
    );
    let text_section = app_sections
        .iter()
        .find(|s| s.name.to_uppercase() == "__TEXT")
        .unwrap();
    text_section.next_section_addr()
}

pub const FUNCTIONS: FunctionExports = &[
    export_c_func!(_NSGetExecutablePath(_, _)),
    export_c_func!(get_end()),
    export_c_func!(get_etext()),
];
