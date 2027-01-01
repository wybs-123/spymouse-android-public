/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! Minimal, deliberately offline CFNetwork support.
//!
//! Some older games initialize analytics/networking SDKs even when no network
//! is available.  They still expect the Core Foundation objects involved in
//! constructing a request to exist.  These shims preserve that object
//! lifecycle while making every stream fail to register or open, so no network
//! access is performed.

use crate::abi::GuestFunction;
use crate::dyld::{export_c_func, ConstantExports, FunctionExports, HostConstant, HostDylib};
use crate::frameworks::core_foundation::cf_allocator::{kCFAllocatorDefault, CFAllocatorRef};
use crate::frameworks::core_foundation::cf_string::CFStringRef;
use crate::frameworks::core_foundation::{CFIndex, CFOptionFlags, CFTypeRef};
use crate::mem::{MutPtr, MutVoidPtr, Ptr};
use crate::objc::{objc_classes, ClassExports, HostObject};
use crate::Environment;

pub const DYLIB: HostDylib = HostDylib {
    path: "/System/Library/Frameworks/CFNetwork.framework/CFNetwork",
    aliases: &[],
    class_exports: &[CLASSES],
    constant_exports: &[CONSTANTS],
    function_exports: &[FUNCTIONS],
};

const CONSTANTS: ConstantExports = &[
    ("_kCFHTTPVersion1_1", HostConstant::NSString("HTTP/1.1")),
    (
        "_kCFStreamPropertyHTTPResponseHeader",
        HostConstant::NSString("kCFStreamPropertyHTTPResponseHeader"),
    ),
    (
        "_kCFStreamPropertySSLSettings",
        HostConstant::NSString("kCFStreamPropertySSLSettings"),
    ),
    (
        "_kCFStreamSSLAllowsAnyRoot",
        HostConstant::NSString("kCFStreamSSLAllowsAnyRoot"),
    ),
    (
        "_kCFStreamSSLAllowsExpiredCertificates",
        HostConstant::NSString("kCFStreamSSLAllowsExpiredCertificates"),
    ),
    (
        "_kCFStreamSSLAllowsExpiredRoots",
        HostConstant::NSString("kCFStreamSSLAllowsExpiredRoots"),
    ),
    (
        "_kCFStreamSSLLevel",
        HostConstant::NSString("kCFStreamSSLLevel"),
    ),
    (
        "_kCFStreamSSLPeerName",
        HostConstant::NSString("kCFStreamSSLPeerName"),
    ),
    (
        "_kCFStreamSSLValidatesCertificateChain",
        HostConstant::NSString("kCFStreamSSLValidatesCertificateChain"),
    ),
    (
        "_kCFStreamSocketSecurityLevelNegotiatedSSL",
        HostConstant::NSString("kCFStreamSocketSecurityLevelNegotiatedSSL"),
    ),
];

const CLASSES: ClassExports = objc_classes! {

(env, this, _cmd);

@implementation _touchHLE_CFHTTPMessage: NSObject
@end

@implementation _touchHLE_CFReadStream: NSObject
@end

};

struct CFHTTPMessageHostObject;
impl HostObject for CFHTTPMessageHostObject {}

struct CFReadStreamHostObject;
impl HostObject for CFReadStreamHostObject {}

type CFHTTPMessageRef = CFTypeRef;
type CFReadStreamRef = CFTypeRef;
type CFURLRef = CFTypeRef;
type CFDataRef = CFTypeRef;
type CFRunLoopRef = CFTypeRef;
type CFRunLoopMode = CFStringRef;

fn assert_default_allocator(env: &Environment, allocator: CFAllocatorRef) {
    assert!(allocator == kCFAllocatorDefault || env.mem.read(allocator).is_system_default());
}

fn CFHTTPMessageCreateRequest(
    env: &mut Environment,
    allocator: CFAllocatorRef,
    _request_method: CFStringRef,
    _url: CFURLRef,
    _http_version: CFStringRef,
) -> CFHTTPMessageRef {
    assert_default_allocator(env, allocator);
    let class = env
        .objc
        .get_known_class("_touchHLE_CFHTTPMessage", &mut env.mem);
    env.objc
        .alloc_object(class, Box::new(CFHTTPMessageHostObject), &mut env.mem)
}

fn CFHTTPMessageSetHeaderFieldValue(
    _env: &mut Environment,
    _message: CFHTTPMessageRef,
    _header_field: CFStringRef,
    _value: CFStringRef,
) {
}

fn CFHTTPMessageSetBody(_env: &mut Environment, _message: CFHTTPMessageRef, _body_data: CFDataRef) {
}

fn CFHTTPMessageCopyHeaderFieldValue(
    _env: &mut Environment,
    _message: CFHTTPMessageRef,
    _header_field: CFStringRef,
) -> CFStringRef {
    Ptr::null()
}

fn CFReadStreamCreateForHTTPRequest(
    env: &mut Environment,
    allocator: CFAllocatorRef,
    _request: CFHTTPMessageRef,
) -> CFReadStreamRef {
    assert_default_allocator(env, allocator);
    let class = env
        .objc
        .get_known_class("_touchHLE_CFReadStream", &mut env.mem);
    env.objc
        .alloc_object(class, Box::new(CFReadStreamHostObject), &mut env.mem)
}

fn CFReadStreamSetProperty(
    _env: &mut Environment,
    _stream: CFReadStreamRef,
    _property_name: CFStringRef,
    _property_value: CFTypeRef,
) -> bool {
    false
}

fn CFReadStreamSetClient(
    _env: &mut Environment,
    _stream: CFReadStreamRef,
    _stream_events: CFOptionFlags,
    _client_callback: GuestFunction,
    _client_context: MutVoidPtr,
) -> bool {
    false
}

fn CFReadStreamScheduleWithRunLoop(
    _env: &mut Environment,
    _stream: CFReadStreamRef,
    _run_loop: CFRunLoopRef,
    _run_loop_mode: CFRunLoopMode,
) {
}

fn CFReadStreamUnscheduleFromRunLoop(
    _env: &mut Environment,
    _stream: CFReadStreamRef,
    _run_loop: CFRunLoopRef,
    _run_loop_mode: CFRunLoopMode,
) {
}

fn CFReadStreamOpen(_env: &mut Environment, _stream: CFReadStreamRef) -> bool {
    false
}

fn CFReadStreamClose(_env: &mut Environment, _stream: CFReadStreamRef) {}

fn CFReadStreamRead(
    _env: &mut Environment,
    _stream: CFReadStreamRef,
    _buffer: MutPtr<u8>,
    _buffer_length: CFIndex,
) -> CFIndex {
    -1
}

fn CFReadStreamCopyError(_env: &mut Environment, _stream: CFReadStreamRef) -> CFTypeRef {
    Ptr::null()
}

fn CFReadStreamCopyProperty(
    _env: &mut Environment,
    _stream: CFReadStreamRef,
    _property_name: CFStringRef,
) -> CFTypeRef {
    Ptr::null()
}

const FUNCTIONS: FunctionExports = &[
    export_c_func!(CFHTTPMessageCopyHeaderFieldValue(_, _)),
    export_c_func!(CFHTTPMessageCreateRequest(_, _, _, _)),
    export_c_func!(CFHTTPMessageSetBody(_, _)),
    export_c_func!(CFHTTPMessageSetHeaderFieldValue(_, _, _)),
    export_c_func!(CFReadStreamClose(_)),
    export_c_func!(CFReadStreamCopyError(_)),
    export_c_func!(CFReadStreamCopyProperty(_, _)),
    export_c_func!(CFReadStreamCreateForHTTPRequest(_, _)),
    export_c_func!(CFReadStreamOpen(_)),
    export_c_func!(CFReadStreamRead(_, _, _)),
    export_c_func!(CFReadStreamScheduleWithRunLoop(_, _, _)),
    export_c_func!(CFReadStreamSetClient(_, _, _, _)),
    export_c_func!(CFReadStreamSetProperty(_, _, _)),
    export_c_func!(CFReadStreamUnscheduleFromRunLoop(_, _, _)),
];
