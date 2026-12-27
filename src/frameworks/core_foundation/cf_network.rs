/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! `CFHost` and `CFStream` network stubs.
//!
//! Old games used these for online features whose servers are long gone.
//! Everything fails gracefully instead of crashing.

use super::cf_allocator::CFAllocatorRef;
use super::cf_string::CFStringRef;
use super::{CFIndex, CFTypeRef};
use crate::dyld::{export_c_func, FunctionExports};
use crate::mem::{ConstPtr, MutPtr, MutVoidPtr, Ptr};
use crate::Environment;

fn CFHostCreateWithName(
    _env: &mut Environment,
    _allocator: CFAllocatorRef,
    _hostname: CFStringRef,
) -> CFTypeRef {
    log!("TODO: CFHostCreateWithName -> NULL");
    Ptr::null()
}
fn CFHostGetAddressing(
    env: &mut Environment,
    _host: CFTypeRef,
    has_been_resolved: MutPtr<bool>,
) -> CFTypeRef {
    if !has_been_resolved.is_null() {
        env.mem.write(has_been_resolved, false);
    }
    Ptr::null()
}
fn CFHostScheduleWithRunLoop(
    _env: &mut Environment,
    _host: CFTypeRef,
    _run_loop: CFTypeRef,
    _mode: CFStringRef,
) {
}
fn CFHostUnscheduleFromRunLoop(
    _env: &mut Environment,
    _host: CFTypeRef,
    _run_loop: CFTypeRef,
    _mode: CFStringRef,
) {
}
fn CFHostSetClient(
    _env: &mut Environment,
    _host: CFTypeRef,
    _callback: MutVoidPtr,
    _context: MutVoidPtr,
) -> bool {
    false
}
fn CFHostStartInfoResolution(
    _env: &mut Environment,
    _host: CFTypeRef,
    _info: i32,
    _error: MutVoidPtr,
) -> bool {
    false
}
fn CFReadStreamClose(_env: &mut Environment, _stream: CFTypeRef) {}
fn CFReadStreamHasBytesAvailable(_env: &mut Environment, _stream: CFTypeRef) -> bool {
    false
}
fn CFReadStreamOpen(_env: &mut Environment, _stream: CFTypeRef) -> bool {
    false
}
fn CFReadStreamRead(
    _env: &mut Environment,
    _stream: CFTypeRef,
    _buffer: MutPtr<u8>,
    _length: CFIndex,
) -> CFIndex {
    -1
}
fn CFReadStreamSetClient(
    _env: &mut Environment,
    _stream: CFTypeRef,
    _events: u32,
    _callback: MutVoidPtr,
    _context: MutVoidPtr,
) -> bool {
    false
}
fn CFReadStreamScheduleWithRunLoop(
    _env: &mut Environment,
    _stream: CFTypeRef,
    _run_loop: CFTypeRef,
    _mode: CFStringRef,
) {
}
fn CFWriteStreamCanAcceptBytes(_env: &mut Environment, _stream: CFTypeRef) -> bool {
    false
}
fn CFWriteStreamClose(_env: &mut Environment, _stream: CFTypeRef) {}
fn CFWriteStreamOpen(_env: &mut Environment, _stream: CFTypeRef) -> bool {
    false
}
fn CFWriteStreamScheduleWithRunLoop(
    _env: &mut Environment,
    _stream: CFTypeRef,
    _run_loop: CFTypeRef,
    _mode: CFStringRef,
) {
}
fn CFWriteStreamSetClient(
    _env: &mut Environment,
    _stream: CFTypeRef,
    _events: u32,
    _callback: MutVoidPtr,
    _context: MutVoidPtr,
) -> bool {
    false
}
fn CFWriteStreamWrite(
    _env: &mut Environment,
    _stream: CFTypeRef,
    _buffer: ConstPtr<u8>,
    _length: CFIndex,
) -> CFIndex {
    -1
}
fn CFStreamCreatePairWithSocketToCFHost(
    env: &mut Environment,
    _allocator: CFAllocatorRef,
    _host: CFTypeRef,
    _port: i32,
    read_stream: MutPtr<CFTypeRef>,
    write_stream: MutPtr<CFTypeRef>,
) {
    if !read_stream.is_null() {
        env.mem.write(read_stream, Ptr::null());
    }
    if !write_stream.is_null() {
        env.mem.write(write_stream, Ptr::null());
    }
}

pub const FUNCTIONS: FunctionExports = &[
    export_c_func!(CFHostCreateWithName(_, _)),
    export_c_func!(CFHostGetAddressing(_, _)),
    export_c_func!(CFHostScheduleWithRunLoop(_, _, _)),
    export_c_func!(CFHostUnscheduleFromRunLoop(_, _, _)),
    export_c_func!(CFHostSetClient(_, _, _)),
    export_c_func!(CFHostStartInfoResolution(_, _, _)),
    export_c_func!(CFReadStreamClose(_)),
    export_c_func!(CFReadStreamHasBytesAvailable(_)),
    export_c_func!(CFReadStreamOpen(_)),
    export_c_func!(CFReadStreamRead(_, _, _)),
    export_c_func!(CFReadStreamSetClient(_, _, _, _)),
    export_c_func!(CFReadStreamScheduleWithRunLoop(_, _, _)),
    export_c_func!(CFWriteStreamCanAcceptBytes(_)),
    export_c_func!(CFWriteStreamClose(_)),
    export_c_func!(CFWriteStreamOpen(_)),
    export_c_func!(CFWriteStreamScheduleWithRunLoop(_, _, _)),
    export_c_func!(CFWriteStreamSetClient(_, _, _, _)),
    export_c_func!(CFWriteStreamWrite(_, _, _)),
    export_c_func!(CFStreamCreatePairWithSocketToCFHost(_, _, _, _, _)),
];
