/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! Minimal `NSOperation` and `NSOperationQueue`.
//! Each operation gets its own thread; dependencies, priorities and
//! concurrency limits are not supported.

use super::ns_thread::detach_new_thread_inner;
use crate::objc::{id, msg, msg_class, objc_classes, release, ClassExports};

pub const CLASSES: ClassExports = objc_classes! {

(env, this, _cmd);

@implementation NSOperation: NSObject

- (())main {
    // Subclasses override this.
}

- (())start {
    let pool: id = msg_class![env; NSAutoreleasePool new];
    () = msg![env; this main];
    release(env, pool);
}

@end

@implementation NSOperationQueue: NSObject

- (())addOperation:(id)operation { // NSOperation *
    let start = env.objc.lookup_selector("start").unwrap();
    let nil_arg = crate::objc::nil;
    detach_new_thread_inner(env, start, operation, nil_arg, /* tolerate_type_mismatch: */ true)
}

@end

};
