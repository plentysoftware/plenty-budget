//! Reading JSON values the way 0.2.1's records need them: a field that's missing or `null` takes its default, a
//! field of the wrong kind makes the record unreadable (as `kotlinx.serialization` refused it), and nothing ever
//! panics on outside input.

use serde_json::{Map, Value};

/// A JSON object.
pub type Obj = Map<String, Value>;

/// Why a record couldn't be read: the field that was wrong. Never shown to people as it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bad(pub String);

impl Bad {
    fn of(key: &str) -> Bad {
        Bad(key.to_string())
    }
}

/// A text field: missing or `null` is `default`; anything other than text is unreadable.
pub fn text(o: &Obj, key: &str, default: &str) -> Result<String, Bad> {
    match o.get(key) {
        None | Some(Value::Null) => Ok(default.to_string()),
        Some(Value::String(s)) => Ok(s.clone()),
        Some(_) => Err(Bad::of(key)),
    }
}

/// A text field that must be there.
pub fn need_text(o: &Obj, key: &str) -> Result<String, Bad> {
    match o.get(key) {
        Some(Value::String(s)) => Ok(s.clone()),
        _ => Err(Bad::of(key)),
    }
}

/// A whole number: missing or `null` is `default`; a number with a fraction, or not a number, is unreadable.
pub fn int(o: &Obj, key: &str, default: i64) -> Result<i64, Bad> {
    match o.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => whole(v).ok_or_else(|| Bad::of(key)),
    }
}

/// A whole number that must be there.
pub fn need_int(o: &Obj, key: &str) -> Result<i64, Bad> {
    o.get(key).and_then(whole).ok_or_else(|| Bad::of(key))
}

/// A whole number that may be `null` (a plan line's `typedSpent`).
pub fn maybe_int(o: &Obj, key: &str) -> Result<Option<i64>, Bad> {
    match o.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => whole(v).map(Some).ok_or_else(|| Bad::of(key)),
    }
}

fn whole(v: &Value) -> Option<i64> {
    match v {
        Value::Number(n) => n.as_i64().or_else(|| {
            // 12.0 is twelve (JSON writers differ); 12.5 isn't a whole number
            let f = n.as_f64()?;
            if f.fract() == 0.0 && f.abs() < 9.0e15 {
                Some(f as i64)
            } else {
                None
            }
        }),
        _ => None,
    }
}

/// A switch: missing or `null` is `default`; anything other than `true` or `false` is unreadable.
pub fn flag(o: &Obj, key: &str, default: bool) -> Result<bool, Bad> {
    match o.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(Value::Bool(b)) => Ok(*b),
        Some(_) => Err(Bad::of(key)),
    }
}

/// A list of objects: missing or `null` is empty; anything else that isn't a list is unreadable.
pub fn objects<'a>(o: &'a Obj, key: &str) -> Result<Vec<&'a Obj>, Bad> {
    match o.get(key) {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Array(a)) => a
            .iter()
            .map(|v| v.as_object().ok_or_else(|| Bad::of(key)))
            .collect(),
        Some(_) => Err(Bad::of(key)),
    }
}

/// The fields of `o` that aren't in `known`, in their order (kept and sent on: handover §9.2).
pub fn others(o: &Obj, known: &[&str]) -> Obj {
    o.iter()
        .filter(|(k, _)| !known.contains(&k.as_str()))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}

/// Lays `change` over `base`: a field in `change` replaces the one in `base`, `null` clears it, and a field
/// `change` doesn't have is left alone (Standard §17 rule 4).
pub fn overlay(base: &Obj, change: &Obj) -> Obj {
    let mut out = base.clone();
    for (k, v) in change {
        if v.is_null() {
            out.remove(k);
        } else {
            out.insert(k.clone(), v.clone());
        }
    }
    out
}

/// Text cut to `max` characters (never in the middle of one).
pub fn take(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn o(v: Value) -> Obj {
        v.as_object().cloned().unwrap()
    }

    #[test]
    fn missing_and_null_take_the_default() {
        let x = o(json!({"a": null, "n": 12, "f": 12.0, "h": 12.5, "s": "x", "b": true}));
        assert_eq!(text(&x, "a", "d").unwrap(), "d");
        assert_eq!(text(&x, "zz", "d").unwrap(), "d");
        assert_eq!(int(&x, "n", 0).unwrap(), 12);
        assert_eq!(int(&x, "f", 0).unwrap(), 12);
        assert!(int(&x, "h", 0).is_err());
        assert!(int(&x, "s", 0).is_err());
        assert!(text(&x, "n", "").is_err());
        assert!(flag(&x, "b", false).unwrap());
        assert!(need_text(&x, "a").is_err());
        assert_eq!(maybe_int(&x, "a").unwrap(), None);
    }

    #[test]
    fn overlay_keeps_clears_and_replaces() {
        let base = o(json!({"a": 1, "b": 2, "c": 3}));
        let change = o(json!({"a": 10, "b": null, "d": 4}));
        assert_eq!(
            Value::Object(overlay(&base, &change)),
            json!({"a": 10, "c": 3, "d": 4})
        );
        assert_eq!(take("héllo", 2), "hé");
    }
}
