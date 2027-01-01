/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! `CAEAGLLayer`.

use super::ca_layer::CALayerHostObject;
use crate::frameworks::core_graphics::{CGPoint, CGRect};
use crate::objc::{id, msg, msg_class, nil, objc_classes, Class, ClassExports};
use crate::Environment;
use crate::present_route::{geometry_reason, Reason, ReportBudget};

thread_local! {
    static ROUTE_REPORTS: std::cell::RefCell<ReportBudget> = Default::default();
}

fn report_route(enabled: bool, layer: id, depth: usize, reason: Reason, details: impl FnOnce() -> String) {
    if !enabled { return; }
    if ROUTE_REPORTS.with(|b| b.borrow_mut().admit(true, layer.to_bits(), depth, reason)) {
        log_no_panic!("present-route layer={layer:?} depth={depth} reason={reason:?} {}", details());
    }
}

pub const CLASSES: ClassExports = objc_classes! {

(env, this, _cmd);

@implementation CAEAGLLayer: CALayer

// EAGLDrawable implementation (the only one)

- (id)drawableProperties {
    // FIXME: do we need to return an empty dictionary rather than nil?
    env.objc.borrow::<CALayerHostObject>(this).drawable_properties
}

- (())setDrawableProperties:(id)props { // NSDictionary<NSString*, id>*
    let props: id = msg![env; props copy];
    env.objc.borrow_mut::<CALayerHostObject>(this).drawable_properties = props;
}

@end

};

/// If there is an opaque `CAEAGLLayer` that covers the entire screen, this
/// returns a pointer to it. Otherwise, it returns [nil].
///
/// To avoid a state management nightmare, we want to have an internal OpenGL ES
/// context for compositing, separate from any OpenGL ES contexts the app uses
/// for its rendering. When we have a `CAEAGLLayer` though, we need to transfer
/// a rendered frame from the app's context to the compositor's context, and
/// unfortunately the most practical way to do this is `glReadPixels()`, which
/// is highly inefficient. To make things efficient, then, we have a shortcut:
/// if the result of composition would be identical to the rendered frame, i.e.
/// there's a single full-screen layer, we skip transferring between contexts
/// and present it directly from the app's context. This function is used to
/// determine when that will happen.
pub fn find_fullscreen_eagl_layer(env: &mut Environment) -> id {
    if env.options.force_composition {
        report_route(env.options.trace_present, nil, 0, Reason::Forced, String::new);
        return nil;
    }

    let windows = env.framework_state.uikit.ui_view.ui_window.windows.clone();
    // Assumes the windows in the list are ordered back-to-front.
    // TODO: this may not be correct once we support windowLevel.
    let Some(top_window) = windows
        .into_iter()
        .rev()
        .find(|&window| !msg![env; window isHidden])
    else {
        report_route(env.options.trace_present, nil, 0, Reason::NoWindow, String::new);
        return nil;
    };

    let screen_bounds: CGRect = {
        let screen: id = msg_class![env; UIScreen mainScreen];
        msg![env; screen bounds]
    };

    let mut layer: id = msg![env; top_window layer];
    let mut depth = 0;

    // Descend through the hierarchy, looking only at the last layer in each
    // list of children, since that should be the one on top.
    // TODO: this is not correct once we support zPosition.
    loop {
        assert!(layer != nil);

        let layer_host_obj: &CALayerHostObject = env.objc.borrow(layer);

        // This is stricter than it should be. In theory we should accumulate
        // the transforms and handle different anchor points etc, but real apps
        // probably only use this common case.
        if let Some(reason) = geometry_reason([
            layer_host_obj.bounds.size != screen_bounds.size,
            layer_host_obj.bounds.origin != (CGPoint { x: 0.0, y: 0.0 }),
            layer_host_obj.anchor_point != (CGPoint { x: 0.5, y: 0.5 }),
            layer_host_obj.position
                != (CGPoint {
                    x: screen_bounds.size.width / 2.0,
                    y: screen_bounds.size.height / 2.0,
                }),
            layer_host_obj.hidden,
            layer_host_obj.opacity != 1.0,
            // TODO: support affine transforms that result in a full-screen
            //       layer (typical example is 90° rotation).
            !layer_host_obj.affine_transform.is_identity(),
        ]) {
            report_route(env.options.trace_present, layer, depth, reason, || format!(
                "screen={screen_bounds:?} bounds={:?} anchor={:?} position={:?} hidden={} opacity={} transform={:?} children={}",
                layer_host_obj.bounds, layer_host_obj.anchor_point, layer_host_obj.position,
                layer_host_obj.hidden, layer_host_obj.opacity, layer_host_obj.affine_transform,
                layer_host_obj.sublayers.len()));
            return nil;
        }

        if let Some(&next) = layer_host_obj.sublayers.last() {
            layer = next;
            depth += 1;
        } else {
            break;
        }
    }

    if !env.objc.borrow::<CALayerHostObject>(layer).opaque {
        report_route(env.options.trace_present, layer, depth, Reason::NotOpaque, String::new);
        return nil;
    }

    let ca_eagl_layer_class: Class = msg_class![env; CAEAGLLayer class];
    if !msg![env; layer isKindOfClass:ca_eagl_layer_class] {
        report_route(env.options.trace_present, layer, depth, Reason::NotEagl, String::new);
        return nil;
    }

    report_route(env.options.trace_present, layer, depth, Reason::Eligible, String::new);
    layer
}

/// For use by `EAGLContext` when presenting to a `CAEAGLLayer`:
/// [std::mem::take]s the buffer used to hold the pixels. It should be passed
/// back to [present_pixels] once it has been filled.
pub fn get_pixels_vec_for_presenting(env: &mut Environment, layer: id) -> Vec<u8> {
    env.objc
        .borrow_mut::<CALayerHostObject>(layer)
        .presented_pixels
        .take()
        .map(|(vec, _width, _height)| vec)
        .unwrap_or_default()
}

/// For use by `EAGLContext` when presenting to a `CAEAGLLayer`: provide the new
/// frame rendered by the app, so it can be used when compositing. The buffer
/// should have been obtained with [get_pixels_vec_for_presenting] before
/// filling. The data must be in RGBA8 format.
pub fn present_pixels(env: &mut Environment, layer: id, pixels: Vec<u8>, width: u32, height: u32) {
    let host_obj = env.objc.borrow_mut::<CALayerHostObject>(layer);
    host_obj.presented_pixels = Some((pixels, width, height));
    host_obj.gles_texture_is_up_to_date = false;
}
