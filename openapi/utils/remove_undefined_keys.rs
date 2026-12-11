//! Port of upstream `lib/utils/remove-undefined-keys.ts`.
//!
//! JSON has no native `undefined`; this Rust port treats top-level `Null`
//! values as the closest sentinel for omitted fields.
#![allow(non_snake_case)]

use serde_json::Value;

pub fn remove_undefined_keys(obj: &mut Value) -> &mut Value {
    if let Value::Object(map) = obj {
        map.retain(|_, value| !value.is_null());
    }
    obj
}

pub fn removeUndefinedKeys(obj: &mut Value) -> &mut Value {
    remove_undefined_keys(obj)
}
