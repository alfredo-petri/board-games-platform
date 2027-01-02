use std::fmt;

use serde::de::{Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Value};

use crate::limits;
use crate::problem::{Code, Problem};

/// Reads the JSON, with the same result as the reader in TypeScript.
pub fn parse(text: &str) -> Result<Value, Problem> {
    if text.len() > limits::BYTES {
        return Err(Problem::with_count(
            "",
            Code::DocumentTooLarge,
            limits::BYTES,
        ));
    }
    if depth(text) > limits::DEPTH {
        return Err(Problem::with_count(
            "",
            Code::DocumentTooDeep,
            limits::DEPTH,
        ));
    }
    match serde_json::from_str(text) {
        Ok(Plain(document)) => Ok(document),
        Err(_) => Err(Problem::new("", Code::InvalidJson)),
    }
}

/// The deepest level of objects and lists, counted before the JSON is read.
fn depth(text: &str) -> usize {
    let mut depth = 0_usize;
    let mut deepest = 0;
    let mut quoted = false;
    let mut bytes = text.bytes();
    while let Some(byte) = bytes.next() {
        match byte {
            b'\\' if quoted => {
                bytes.next();
            }
            b'"' => quoted = !quoted,
            b'{' | b'[' if !quoted => {
                depth += 1;
                deepest = depth.max(deepest);
            }
            b'}' | b']' if !quoted => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    deepest
}

/// A value in which every key is only a key. When another crate turns on `raw_value`, as SQLx does,
/// `Value` itself reads the text under a reserved key as one more document.
struct Plain(Value);

impl<'de> Deserialize<'de> for Plain {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(PlainVisitor)
    }
}

struct PlainVisitor;

impl<'de> Visitor<'de> for PlainVisitor {
    type Value = Plain;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON value")
    }

    fn visit_unit<E>(self) -> Result<Plain, E> {
        Ok(Plain(Value::Null))
    }

    fn visit_bool<E>(self, value: bool) -> Result<Plain, E> {
        Ok(Plain(value.into()))
    }

    fn visit_i64<E>(self, value: i64) -> Result<Plain, E> {
        Ok(Plain(value.into()))
    }

    fn visit_u64<E>(self, value: u64) -> Result<Plain, E> {
        Ok(Plain(value.into()))
    }

    fn visit_f64<E>(self, value: f64) -> Result<Plain, E> {
        Ok(Plain(value.into()))
    }

    fn visit_str<E>(self, value: &str) -> Result<Plain, E> {
        Ok(Plain(value.into()))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut access: A) -> Result<Plain, A::Error> {
        let mut items = Vec::new();
        while let Some(Plain(item)) = access.next_element()? {
            items.push(item);
        }
        Ok(Plain(Value::Array(items)))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut access: A) -> Result<Plain, A::Error> {
        let mut fields = Map::new();
        while let Some((name, Plain(value))) = access.next_entry()? {
            fields.insert(name, value);
        }
        Ok(Plain(Value::Object(fields)))
    }
}
