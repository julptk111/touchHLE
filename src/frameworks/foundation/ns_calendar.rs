/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! `NSCalendar` and `NSDateComponents` (Gregorian, UTC only).

use super::ns_date::NSDateHostObject;
use super::{NSInteger, NSTimeInterval, NSUInteger};
use crate::frameworks::core_foundation::time::SECS_FROM_UNIX_TO_APPLE_EPOCHS;
use crate::libc::time::{calendar_date_to_timestamp, time_t, timestamp_to_calendar_date, tm};
use crate::objc::{
    autorelease, id, msg_class, objc_classes, ClassExports, HostObject, NSZonePtr,
};

const UNDEFINED: NSInteger = 0x7fffffff;

struct NSDateComponentsHostObject {
    year: NSInteger,
    month: NSInteger,
    day: NSInteger,
    hour: NSInteger,
    minute: NSInteger,
    second: NSInteger,
    weekday: NSInteger,
}
impl HostObject for NSDateComponentsHostObject {}
impl Default for NSDateComponentsHostObject {
    fn default() -> Self {
        NSDateComponentsHostObject {
            year: UNDEFINED,
            month: UNDEFINED,
            day: UNDEFINED,
            hour: UNDEFINED,
            minute: UNDEFINED,
            second: UNDEFINED,
            weekday: UNDEFINED,
        }
    }
}

pub const CLASSES: ClassExports = objc_classes! {

(env, this, _cmd);

@implementation NSCalendar: NSObject

+ (id)currentCalendar {
    let new = env.objc.alloc_object(this, Box::new(crate::objc::TrivialHostObject), &mut env.mem);
    autorelease(env, new)
}

- (id)components:(NSUInteger)_unit_flags fromDate:(id)date { // NSDate *
    let interval = env.objc.borrow::<NSDateHostObject>(date).time_interval;
    let unix = interval.floor() as i64 + SECS_FROM_UNIX_TO_APPLE_EPOCHS as i64;
    let t = timestamp_to_calendar_date(unix as time_t);
    // 1 Jan 1970 was a Thursday. Sunday is 1.
    let weekday = (unix.div_euclid(86400) + 4).rem_euclid(7) + 1;

    let components: id = msg_class![env; NSDateComponents alloc];
    *env.objc.borrow_mut::<NSDateComponentsHostObject>(components) = NSDateComponentsHostObject {
        year: 1900 + t.tm_year,
        month: t.tm_mon + 1,
        day: t.tm_mday,
        hour: t.tm_hour,
        minute: t.tm_min,
        second: t.tm_sec,
        weekday: weekday as NSInteger,
    };
    autorelease(env, components)
}

- (id)dateFromComponents:(id)components { // NSDateComponents *
    let c = env.objc.borrow::<NSDateComponentsHostObject>(components);
    let get = |value: NSInteger, default: NSInteger| if value == UNDEFINED { default } else { value };
    let date = tm::from(
        get(c.year, 2001).clamp(1970, 2037) as u16,
        get(c.month, 1).clamp(1, 12) as u8,
        get(c.day, 1).clamp(1, 31) as u8,
        get(c.hour, 0).clamp(0, 23) as u8,
        get(c.minute, 0).clamp(0, 59) as u8,
        get(c.second, 0).clamp(0, 59) as u8,
    );
    let unix = calendar_date_to_timestamp(date) as i64;
    let interval = (unix - SECS_FROM_UNIX_TO_APPLE_EPOCHS as i64) as NSTimeInterval;
    msg_class![env; NSDate dateWithTimeIntervalSinceReferenceDate:interval]
}

@end

@implementation NSDateComponents: NSObject

+ (id)allocWithZone:(NSZonePtr)_zone {
    let host_object = Box::<NSDateComponentsHostObject>::default();
    env.objc.alloc_object(this, host_object, &mut env.mem)
}

- (NSInteger)year { env.objc.borrow::<NSDateComponentsHostObject>(this).year }
- (NSInteger)month { env.objc.borrow::<NSDateComponentsHostObject>(this).month }
- (NSInteger)day { env.objc.borrow::<NSDateComponentsHostObject>(this).day }
- (NSInteger)hour { env.objc.borrow::<NSDateComponentsHostObject>(this).hour }
- (NSInteger)minute { env.objc.borrow::<NSDateComponentsHostObject>(this).minute }
- (NSInteger)second { env.objc.borrow::<NSDateComponentsHostObject>(this).second }
- (NSInteger)weekday { env.objc.borrow::<NSDateComponentsHostObject>(this).weekday }

- (())setYear:(NSInteger)v { env.objc.borrow_mut::<NSDateComponentsHostObject>(this).year = v; }
- (())setMonth:(NSInteger)v { env.objc.borrow_mut::<NSDateComponentsHostObject>(this).month = v; }
- (())setDay:(NSInteger)v { env.objc.borrow_mut::<NSDateComponentsHostObject>(this).day = v; }
- (())setHour:(NSInteger)v { env.objc.borrow_mut::<NSDateComponentsHostObject>(this).hour = v; }
- (())setMinute:(NSInteger)v { env.objc.borrow_mut::<NSDateComponentsHostObject>(this).minute = v; }
- (())setSecond:(NSInteger)v { env.objc.borrow_mut::<NSDateComponentsHostObject>(this).second = v; }

@end

};
