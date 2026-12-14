//! Canonical encoding and domain-separated digests (§07, §11).
//!
//! Implements the subset of RFC 8785 (JSON Canonicalization Scheme) that HCP
//! G1 schemas use: objects, arrays, strings, booleans, null and **integers in
//! the IEEE-754 safe range**. Non-integer numbers are rejected rather than
//! canonicalized, because the spec restricts canonical encoding to tested field
//! types; a float in an authority payload is treated as a schema error.
//!
//! The digest is `SHA-256(domain || 0x00 || canonical_bytes)` where `domain` is
//! a versioned label such as `"HCP-ACTION-ENVELOPE/v1"`. Different object kinds
//! therefore never share a digest even if their canonical bytes coincide.

use serde::Serialize;
use serde_json::Value;
use sha2::{Digest as _, Sha256};
use std::fmt;

/// Largest integer that round-trips exactly through an IEEE-754 double.
pub const MAX_SAFE_INTEGER: i64 = (1 << 53) - 1;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum CanonicalError {
    #[error("non-integer number is not allowed in canonical HCP payloads")]
    NonInteger,
    #[error("integer outside the safe range ±(2^53-1)")]
    IntegerOutOfRange,
    #[error("value could not be serialized: {0}")]
    Serialize(String),
    #[error("nesting exceeds {0} levels")]
    TooDeep(usize),
}

/// Maximum nesting depth accepted by the canonicalizer (bounded input, §11).
pub const MAX_DEPTH: usize = 64;

/// Serialize any value to RFC 8785 canonical bytes (restricted subset).
pub fn to_canonical_bytes<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>, CanonicalError> {
    let v = serde_json::to_value(value).map_err(|e| CanonicalError::Serialize(e.to_string()))?;
    let mut out = Vec::with_capacity(256);
    write_value(&v, &mut out, 0)?;
    Ok(out)
}

fn write_value(v: &Value, out: &mut Vec<u8>, depth: usize) -> Result<(), CanonicalError> {
    if depth > MAX_DEPTH {
        return Err(CanonicalError::TooDeep(MAX_DEPTH));
    }
    match v {
        Value::Null => out.extend_from_slice(b"null"),
        Value::Bool(true) => out.extend_from_slice(b"true"),
        Value::Bool(false) => out.extend_from_slice(b"false"),
        Value::Number(n) => {
            let i = if let Some(i) = n.as_i64() {
                i
            } else if n.as_u64().is_some() {
                return Err(CanonicalError::IntegerOutOfRange);
            } else {
                return Err(CanonicalError::NonInteger);
            };
            if !(-MAX_SAFE_INTEGER..=MAX_SAFE_INTEGER).contains(&i) {
                return Err(CanonicalError::IntegerOutOfRange);
            }
            out.extend_from_slice(i.to_string().as_bytes());
        }
        Value::String(s) => write_string(s, out),
        Value::Array(items) => {
            out.push(b'[');
            for (n, item) in items.iter().enumerate() {
                if n > 0 {
                    out.push(b',');
                }
                write_value(item, out, depth + 1)?;
            }
            out.push(b']');
        }
        Value::Object(map) => {
            // RFC 8785 §3.2.3: sort member names by their UTF-16 code units.
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
            out.push(b'{');
            for (n, k) in keys.into_iter().enumerate() {
                if n > 0 {
                    out.push(b',');
                }
                write_string(k, out);
                out.push(b':');
                write_value(&map[k], out, depth + 1)?;
            }
            out.push(b'}');
        }
    }
    Ok(())
}

/// ECMAScript `JSON.stringify` string serialization, as required by RFC 8785.
fn write_string(s: &str, out: &mut Vec<u8>) {
    out.push(b'"');
    for c in s.chars() {
        match c {
            '"' => out.extend_from_slice(b"\\\""),
            '\\' => out.extend_from_slice(b"\\\\"),
            '\u{08}' => out.extend_from_slice(b"\\b"),
            '\u{09}' => out.extend_from_slice(b"\\t"),
            '\u{0A}' => out.extend_from_slice(b"\\n"),
            '\u{0C}' => out.extend_from_slice(b"\\f"),
            '\u{0D}' => out.extend_from_slice(b"\\r"),
            c if (c as u32) < 0x20 => {
                out.extend_from_slice(format!("\\u{:04x}", c as u32).as_bytes());
            }
            c => {
                let mut buf = [0u8; 4];
                out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
            }
        }
    }
    out.push(b'"');
}

/// A versioned domain-separation label for digests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Domain(pub &'static str);

impl Domain {
    pub const ACTION_ENVELOPE_V1: Domain = Domain("HCP-ACTION-ENVELOPE/v1");
    pub const ARCHIVE_MANIFEST_V1: Domain = Domain("HCP-ARCHIVE-MANIFEST/v1");
    pub const RECEIPT_V1: Domain = Domain("HCP-RECEIPT/v1");
    pub const KEY_TRANSITION_V1: Domain = Domain("HCP-KEY-TRANSITION/v1");
    pub const CANDIDATE_MANIFEST_V1: Domain = Domain("HCP-CANDIDATE-MANIFEST/v1");
}

/// SHA-256 digest with domain separation.
#[derive(Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct Digest(#[serde(with = "hex_32")] pub [u8; 32]);

impl fmt::Debug for Digest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "sha256:{}", hex::encode(self.0))
    }
}

impl fmt::Display for Digest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self, f)
    }
}

/// Digest canonical bytes under a domain label.
pub fn digest_bytes(domain: Domain, canonical: &[u8]) -> Digest {
    let mut h = Sha256::new();
    h.update(domain.0.as_bytes());
    h.update([0u8]);
    h.update(canonical);
    Digest(h.finalize().into())
}

/// Canonicalize then digest a value under a domain label.
pub fn digest<T: Serialize + ?Sized>(domain: Domain, value: &T) -> Result<Digest, CanonicalError> {
    Ok(digest_bytes(domain, &to_canonical_bytes(value)?))
}

mod hex_32 {
    use serde::{Deserialize, Deserializer, Serializer};
    pub fn serialize<S: Serializer>(b: &[u8; 32], s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&hex::encode(b))
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<[u8; 32], D::Error> {
        let s = String::deserialize(d)?;
        let mut out = [0u8; 32];
        hex::decode_to_slice(&s, &mut out).map_err(serde::de::Error::custom)?;
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn canon(v: Value) -> String {
        String::from_utf8(to_canonical_bytes(&v).unwrap()).unwrap()
    }

    #[test]
    fn sorts_keys_and_strips_whitespace() {
        assert_eq!(
            canon(json!({"b": 1, "a": [true, null, "x"]})),
            r#"{"a":[true,null,"x"],"b":1}"#
        );
    }

    #[test]
    fn sorts_by_utf16_code_units_not_utf8() {
        // In UTF-8 byte order U+FB33 sorts first; in UTF-16 code-unit order U+1F600
        // (surrogates 0xD83D 0xDE00) sorts first. RFC 8785 requires UTF-16 order.
        let v = json!({"\u{1F600}": 1, "\u{FB33}": 2});
        assert_eq!(canon(v), "{\"\u{1F600}\":1,\"\u{FB33}\":2}");
    }

    #[test]
    fn escapes_like_ecmascript() {
        assert_eq!(
            canon(json!("a\"b\\c\n\u{1}\u{7f}é")),
            "\"a\\\"b\\\\c\\n\\u0001\u{7f}é\""
        );
    }

    #[test]
    fn rejects_floats_and_unsafe_integers() {
        assert_eq!(
            to_canonical_bytes(&json!(1.5)),
            Err(CanonicalError::NonInteger)
        );
        assert_eq!(
            to_canonical_bytes(&json!(1u64 << 53)),
            Err(CanonicalError::IntegerOutOfRange)
        );
        assert_eq!(
            to_canonical_bytes(&json!(u64::MAX)),
            Err(CanonicalError::IntegerOutOfRange)
        );
        assert!(to_canonical_bytes(&json!(MAX_SAFE_INTEGER)).is_ok());
        assert!(to_canonical_bytes(&json!(-MAX_SAFE_INTEGER)).is_ok());
    }

    #[test]
    fn rejects_excess_nesting() {
        let mut v = json!(0);
        for _ in 0..=MAX_DEPTH + 1 {
            v = json!([v]);
        }
        assert_eq!(
            to_canonical_bytes(&v),
            Err(CanonicalError::TooDeep(MAX_DEPTH))
        );
    }

    #[test]
    fn domain_separation_changes_digest() {
        let v = json!({"x": 1});
        assert_ne!(
            digest(Domain::ACTION_ENVELOPE_V1, &v).unwrap(),
            digest(Domain::RECEIPT_V1, &v).unwrap()
        );
    }

    #[test]
    fn known_vector() {
        // Golden vector: SHA-256("HCP-ACTION-ENVELOPE/v1" || 0x00 || "{\"a\":1}").
        let d = digest(Domain::ACTION_ENVELOPE_V1, &json!({"a": 1})).unwrap();
        let mut h = Sha256::new();
        h.update(b"HCP-ACTION-ENVELOPE/v1\0{\"a\":1}");
        assert_eq!(d.0, <[u8; 32]>::from(h.finalize()));
    }

    proptest::proptest! {
        /// Canonical form is independent of key insertion order.
        #[test]
        fn insertion_order_irrelevant(pairs in proptest::collection::vec(("[a-zA-Z0-9_\\-é]{0,8}", -1000i64..1000), 0..12)) {
            let mut fwd = serde_json::Map::new();
            for (k, v) in &pairs { fwd.insert(k.clone(), json!(v)); }
            let mut rev = serde_json::Map::new();
            for (k, _) in pairs.iter().rev() { rev.insert(k.clone(), fwd[k].clone()); }
            proptest::prop_assert_eq!(
                to_canonical_bytes(&Value::Object(fwd)).unwrap(),
                to_canonical_bytes(&Value::Object(rev)).unwrap()
            );
        }

        /// Canonical bytes re-parse to an equal value and are a fixed point.
        #[test]
        fn canonical_is_fixed_point(s in ".{0,40}", n in -MAX_SAFE_INTEGER..=MAX_SAFE_INTEGER) {
            let v = json!({"s": s, "n": n, "l": [s, n]});
            let c1 = to_canonical_bytes(&v).unwrap();
            let back: Value = serde_json::from_slice(&c1).unwrap();
            proptest::prop_assert_eq!(&back, &v);
            proptest::prop_assert_eq!(to_canonical_bytes(&back).unwrap(), c1);
        }
    }
}
