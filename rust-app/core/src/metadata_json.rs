//! Fail closed before deserializing extensible objects into maps. Serde's
//! default map handling would silently keep only the last of two equal keys.
use serde::de::{self, DeserializeOwned, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};
use std::collections::BTreeSet;

struct Checked;
impl<'de> Deserialize<'de> for Checked {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_any(Checked)
    }
}
impl<'de> Visitor<'de> for Checked {
    type Value = Self;
    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("JSON with unique keys")
    }
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self, A::Error> {
        let mut seen = BTreeSet::new();
        while let Some(key) = map.next_key::<String>()? {
            if !seen.insert(key) {
                return Err(de::Error::custom("Duplicate metadata key"));
            }
            map.next_value::<Checked>()?;
        }
        Ok(self)
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut items: A) -> Result<Self, A::Error> {
        while items.next_element::<Checked>()?.is_some() {}
        Ok(self)
    }
    fn visit_bool<E>(self, _: bool) -> Result<Self, E> {
        Ok(self)
    }
    fn visit_unit<E>(self) -> Result<Self, E> {
        Ok(self)
    }
    fn visit_str<E>(self, _: &str) -> Result<Self, E> {
        Ok(self)
    }
    fn visit_f64<E>(self, _: f64) -> Result<Self, E> {
        Ok(self)
    }
    fn visit_i64<E>(self, _: i64) -> Result<Self, E> {
        Ok(self)
    }
    fn visit_u64<E>(self, _: u64) -> Result<Self, E> {
        Ok(self)
    }
}

pub(crate) fn parse<T: DeserializeOwned>(raw: &str) -> Result<T, String> {
    limited(raw, crate::metadata::MAX_BYTES)
}
pub(crate) fn limited<T: DeserializeOwned>(raw: &str, limit: usize) -> Result<T, String> {
    if raw.len() > limit {
        return Err("Metadata exceeds 4 MiB.".into());
    }
    if raw.contains('{') {
        serde_json::from_str::<Checked>(raw).map_err(|e| e.to_string())?;
    }
    // serde_json falls back to f64 for overflowing integer literals. Check
    // integer tokens before that conversion, ignoring digits inside strings.
    let bytes = raw.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => {
                i += 1;
                while i < bytes.len() && bytes[i] != b'"' {
                    i += if bytes[i] == b'\\' { 2 } else { 1 };
                }
                i += 1;
            }
            b'-' | b'0'..=b'9' => {
                let start = i;
                while i < bytes.len()
                    && matches!(bytes[i], b'0'..=b'9' | b'-' | b'+' | b'e' | b'E' | b'.')
                {
                    i += 1;
                }
                let token = &raw[start..i];
                if token.len() >= 19
                    && !token.contains(['.', 'e', 'E'])
                    && token.parse::<i64>().is_err()
                    && token.parse::<u64>().is_err()
                {
                    return Err("Integer outside the supported i64/u64 range. Use text for larger exact numbers.".into());
                }
            }
            _ => i += 1,
        }
    }
    serde_json::from_str(raw).map_err(|e| e.to_string())
}
