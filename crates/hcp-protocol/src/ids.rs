//! Stable random identifiers (§05). An ID identifies an HCP entity; it never
//! proves legal identity, consciousness or authority.

use rand_core::{OsRng, RngCore};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum IdError {
    #[error("identifier must start with prefix `{0}_`")]
    WrongPrefix(&'static str),
    #[error("identifier body must be 32 lowercase hex characters")]
    BadBody,
}

macro_rules! hcp_id {
    ($name:ident, $prefix:literal, $doc:literal) => {
        #[doc = $doc]
        #[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name([u8; 16]);

        impl $name {
            pub const PREFIX: &'static str = $prefix;

            /// Generate a fresh 128-bit random identifier from the OS RNG.
            pub fn generate() -> Self {
                let mut b = [0u8; 16];
                OsRng.fill_bytes(&mut b);
                Self(b)
            }

            /// Build from fixed bytes. Intended for deterministic synthetic fixtures.
            pub const fn from_bytes(b: [u8; 16]) -> Self { Self(b) }

            pub fn as_bytes(&self) -> &[u8; 16] { &self.0 }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}_{}", $prefix, hex::encode(self.0))
            }
        }

        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { fmt::Display::fmt(self, f) }
        }

        impl FromStr for $name {
            type Err = IdError;
            fn from_str(s: &str) -> Result<Self, IdError> {
                let body = s
                    .strip_prefix(concat!($prefix, "_"))
                    .ok_or(IdError::WrongPrefix($prefix))?;
                if body.len() != 32 || body.bytes().any(|c| !matches!(c, b'0'..=b'9' | b'a'..=b'f')) {
                    return Err(IdError::BadBody);
                }
                let mut b = [0u8; 16];
                hex::decode_to_slice(body, &mut b).map_err(|_| IdError::BadBody)?;
                Ok(Self(b))
            }
        }

        impl Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                s.collect_str(self)
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                let s = String::deserialize(d)?;
                s.parse().map_err(serde::de::Error::custom)
            }
        }
    };
}

hcp_id!(
    SubjectId,
    "sub",
    "HCP subject (a person's stable random ID; not verified legal status)."
);
hcp_id!(
    DeviceId,
    "dev",
    "Enrolled device instance. Restore always creates a new one."
);
hcp_id!(
    AgentId,
    "agt",
    "Runtime/workflow agent instance; holds only scoped expiring grants."
);
hcp_id!(
    RepresentationId,
    "rep",
    "Labeled derivative representation; never inherits identity or authority."
);
hcp_id!(RecordId, "rec", "Governed memory record.");
hcp_id!(
    SourceId,
    "src",
    "Provenance source (file, account item, ...)."
);
hcp_id!(
    ClaimId,
    "clm",
    "Claim derived from or asserted about sources."
);
hcp_id!(
    TaskId,
    "tsk",
    "User task that binds agents, grants and budgets."
);
hcp_id!(SessionId, "ses", "Authenticated local session.");
hcp_id!(JobId, "job", "Broker job (durable intent).");
hcp_id!(GrantId, "grt", "Grant issued by the kernel.");
hcp_id!(ArchiveId, "arc", "Encrypted archive.");
hcp_id!(KeyId, "key", "Key record in a key lineage.");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_prefix_enforced() {
        let s = SubjectId::generate();
        let text = s.to_string();
        assert!(text.starts_with("sub_"));
        assert_eq!(text.parse::<SubjectId>().unwrap(), s);
        // A device ID must not parse as a subject ID (no silent identity confusion, C02).
        let d = DeviceId::generate().to_string();
        assert_eq!(d.parse::<SubjectId>(), Err(IdError::WrongPrefix("sub")));
    }

    #[test]
    fn rejects_uppercase_and_bad_length() {
        assert_eq!("sub_ABCDEF".parse::<SubjectId>(), Err(IdError::BadBody));
        assert_eq!(
            "sub_0123456789ABCDEF0123456789abcdef".parse::<SubjectId>(),
            Err(IdError::BadBody)
        );
    }

    #[test]
    fn serde_uses_text_form() {
        let r = RecordId::from_bytes([7; 16]);
        let j = serde_json::to_string(&r).unwrap();
        assert_eq!(j, "\"rec_07070707070707070707070707070707\"");
        assert_eq!(serde_json::from_str::<RecordId>(&j).unwrap(), r);
    }
}
