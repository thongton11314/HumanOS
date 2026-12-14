//! Data classification D0–D3 (§06) and the MVP disclosure rules (§07).

use serde::{Deserialize, Serialize};

/// Sensitivity class. Ordered from least to most restrictive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Classification {
    /// Public.
    D0,
    /// Personal.
    D1,
    /// Sensitive. Unknown data is treated as D2. MVP: local only.
    D2,
    /// Secret. Never enters model context.
    D3,
}

/// Where a piece of context is about to go.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Destination {
    /// Isolated local inference worker.
    LocalModel,
    /// Opt-in cloud model adapter.
    RemoteModel,
    /// External provider payload, e.g. a calendar event body.
    ExternalPayload,
    /// Stays inside the encrypted vault (search, display to the user).
    LocalVault,
}

impl Classification {
    /// Default for missing or unparseable labels (§06: "Unknown = D2").
    pub const UNKNOWN: Classification = Classification::D2;

    /// Parse a label, failing closed to D2 for anything unrecognized.
    pub fn parse_or_unknown(label: Option<&str>) -> Self {
        match label {
            Some("D0") => Self::D0,
            Some("D1") => Self::D1,
            Some("D2") => Self::D2,
            Some("D3") => Self::D3,
            _ => Self::UNKNOWN,
        }
    }

    /// Derived records inherit the maximum restriction of their sources plus
    /// any context-level sensitivity (§06). An empty source set is Unknown.
    pub fn inherit<I: IntoIterator<Item = Classification>>(
        sources: I,
        context: Option<Classification>,
    ) -> Self {
        let mut it = sources.into_iter().peekable();
        if it.peek().is_none() && context.is_none() {
            return Self::UNKNOWN;
        }
        it.chain(context).max().unwrap_or(Self::UNKNOWN)
    }

    /// The MVP hard ceiling for a destination, *before* any grant is checked.
    ///
    /// This is a necessary condition only: D0/D1 to a remote model still needs a
    /// destination- and purpose-scoped grant from the kernel. A user grant can
    /// never lift this ceiling (hard constraints are not overridable, §07).
    pub fn permitted_by_mvp_ceiling(self, dest: Destination) -> bool {
        match dest {
            Destination::LocalVault => true,
            Destination::LocalModel => self <= Self::D2,
            Destination::RemoteModel | Destination::ExternalPayload => self <= Self::D1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Classification::*;
    use super::*;

    #[test]
    fn unknown_fails_closed_to_d2() {
        assert_eq!(Classification::parse_or_unknown(None), D2);
        assert_eq!(Classification::parse_or_unknown(Some("d1")), D2);
        assert_eq!(Classification::parse_or_unknown(Some("D0")), D0);
    }

    #[test]
    fn inheritance_takes_maximum() {
        assert_eq!(Classification::inherit([D0, D1], None), D1);
        assert_eq!(Classification::inherit([D0], Some(D2)), D2);
        assert_eq!(Classification::inherit([], None), D2);
        assert_eq!(Classification::inherit([], Some(D0)), D0);
    }

    #[test]
    fn d3_never_reaches_any_model() {
        assert!(!D3.permitted_by_mvp_ceiling(Destination::LocalModel));
        assert!(!D3.permitted_by_mvp_ceiling(Destination::RemoteModel));
        assert!(D3.permitted_by_mvp_ceiling(Destination::LocalVault));
    }

    #[test]
    fn d2_stays_local() {
        assert!(D2.permitted_by_mvp_ceiling(Destination::LocalModel));
        assert!(!D2.permitted_by_mvp_ceiling(Destination::RemoteModel));
        assert!(!D2.permitted_by_mvp_ceiling(Destination::ExternalPayload));
        assert!(D1.permitted_by_mvp_ceiling(Destination::RemoteModel));
    }

    proptest::proptest! {
        #[test]
        fn derived_never_less_restrictive_than_any_source(srcs in proptest::collection::vec(0u8..4, 1..10)) {
            let all = [D0, D1, D2, D3];
            let cls: Vec<_> = srcs.iter().map(|&i| all[i as usize]).collect();
            let d = Classification::inherit(cls.clone(), None);
            for c in cls { proptest::prop_assert!(d >= c); }
        }
    }
}
