/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! `UIAlertView`.

use crate::frameworks::foundation::{ns_string, NSInteger};
use crate::objc::{id, impl_HostObject_with_superclass, msg, msg_super, nil, objc_classes, retain, release, ClassExports, NSZonePtr};
use std::borrow::Cow;

#[derive(Default)]
struct UIAlertViewHostObject {
    superclass: super::UIViewHostObject,
    delegate: id, // UIKit delegate is non-retaining.
    visible: bool,
    dismissing: bool,
}
impl_HostObject_with_superclass!(UIAlertViewHostObject);

pub const CLASSES: ClassExports = objc_classes! {

(env, this, _cmd);

@implementation UIAlertView: UIView

+ (id)allocWithZone:(NSZonePtr)_zone {
    env.objc.alloc_object(this, Box::<UIAlertViewHostObject>::default(), &mut env.mem)
}

- (id)initWithTitle:(id)title
                      message:(id)message
                     delegate:(id)delegate
            cancelButtonTitle:(id)cancelButtonTitle
            otherButtonTitles:(id)otherButtonTitles {

    log!("TODO: [(UIAlertView*){:?} initWithTitle:{:?} message:{:?} delegate:{:?} cancelButtonTitle:{:?} otherButtonTitles:{:?}]", this, title, message, delegate, cancelButtonTitle, otherButtonTitles);

    let msg = if message == nil { Cow::from("(nil)") } else { ns_string::to_rust_string(env, message) };
    let title = if title == nil { Cow::from("(nil)") } else { ns_string::to_rust_string(env, title) };
    log!("UIAlertView: title: {:?}, message: {:?}", title, msg);

    let this: id = msg_super![env; this init];
    env.objc.borrow_mut::<UIAlertViewHostObject>(this).delegate = delegate;
    this
}

- (id)delegate { env.objc.borrow::<UIAlertViewHostObject>(this).delegate }
- (())setDelegate:(id)delegate { env.objc.borrow_mut::<UIAlertViewHostObject>(this).delegate = delegate; }
- (bool)isVisible { env.objc.borrow::<UIAlertViewHostObject>(this).visible }

- (())addButtonWithTitle:(id)title {
    log!("TODO: [(UIAlertView *){:?} addButtonWithTitle:{}]", this, ns_string::to_rust_string(env, title));
}

- (())show {
    log!("TODO: [(UIAlertView*){:?} show]", this);
    let state = env.objc.borrow_mut::<UIAlertViewHostObject>(this);
    if !state.visible && !state.dismissing {
        state.visible = true;
        // A displayed alert owns its lifetime until dismissal, even if the
        // caller releases its construction reference.
        retain(env, this);
    }
}

- (())dismissWithClickedButtonIndex:(NSInteger)index animated:(bool)_animated {
    let state = env.objc.borrow_mut::<UIAlertViewHostObject>(this);
    if !state.visible || state.dismissing { return; }
    state.dismissing = true;
    let delegate = state.delegate;
    // Keep the callback receiver alive across guest re-entry. Do not synthesize
    // a user click: programmatic dismissal sends only dismissal notifications.
    retain(env, delegate);
    let sel = env.objc.register_host_selector("alertView:willDismissWithButtonIndex:".into(), &mut env.mem);
    if msg![env; delegate respondsToSelector:sel] {
        () = msg![env; delegate alertView:this willDismissWithButtonIndex:index];
    }
    env.objc.borrow_mut::<UIAlertViewHostObject>(this).visible = false;
    () = msg![env; this setHidden:true];
    let sel = env.objc.register_host_selector("alertView:didDismissWithButtonIndex:".into(), &mut env.mem);
    if msg![env; delegate respondsToSelector:sel] {
        () = msg![env; delegate alertView:this didDismissWithButtonIndex:index];
    }
    env.objc.borrow_mut::<UIAlertViewHostObject>(this).dismissing = false;
    log!("UIAlertView dismissed programmatically index={index}");
    release(env, delegate);
    release(env, this);
}

@end

};
