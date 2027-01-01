/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! Minimal, privacy-preserving CoreTelephony implementation.
//!
//! Legacy games commonly query the carrier only for analytics. touchHLE does
//! not expose host telephony data, so report that no cellular provider exists.

use crate::dyld::HostDylib;
use crate::objc::{id, nil, objc_classes, ClassExports};

pub const DYLIB: HostDylib = HostDylib {
    path: "/System/Library/Frameworks/CoreTelephony.framework/CoreTelephony",
    aliases: &[],
    class_exports: &[CLASSES],
    constant_exports: &[],
    function_exports: &[],
};

const CLASSES: ClassExports = objc_classes! {

(env, this, _cmd);

@implementation CTTelephonyNetworkInfo: NSObject

- (id)subscriberCellularProvider {
    nil
}

@end

};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exports_the_legacy_network_info_class() {
        assert!(CLASSES
            .iter()
            .any(|(name, _)| *name == "CTTelephonyNetworkInfo"));
    }
}
