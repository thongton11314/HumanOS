//! Broker job state machine (§08, diagram V07).
//!
//! External side effects are distributed operations, not exactly-once
//! transactions. A timeout after dispatch is `Unknown`, and `Unknown` can only
//! leave through reconciliation (I06).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum JobState {
    Proposed,
    AwaitingApproval,
    Authorized,
    Dispatching,
    Succeeded,
    /// Known failure: provider confirmed the effect did not happen.
    Failed,
    /// Outcome uncertain. Never auto-retried; retained beyond receipt expiry.
    Unknown,
    Denied,
    Rejected,
    Expired,
    Cancelled,
}

use JobState::*;

/// Every legal transition. Anything not listed is illegal.
pub const TRANSITIONS: &[(JobState, JobState)] = &[
    (Proposed, AwaitingApproval),
    (Proposed, Authorized), // capability without exact-approval requirement
    (Proposed, Denied),
    (Proposed, Cancelled),
    (AwaitingApproval, Authorized),
    (AwaitingApproval, Rejected),
    (AwaitingApproval, Expired),
    (Authorized, Dispatching),
    (Authorized, Expired),
    (Authorized, Cancelled),
    (Dispatching, Succeeded),
    (Dispatching, Failed),
    (Dispatching, Unknown),
    // Reconciliation resolves an uncertain outcome to a confirmed one.
    (Unknown, Succeeded),
    (Unknown, Failed),
];

impl JobState {
    pub fn can_transition_to(self, next: JobState) -> bool {
        TRANSITIONS.contains(&(self, next))
    }

    pub fn is_terminal(self) -> bool {
        !TRANSITIONS.iter().any(|(from, _)| *from == self)
    }

    /// May this job be included in a backup? All jobs may be preserved as
    /// *non-executable* evidence; this tells the archive writer whether the
    /// record must be kept until resolved (Unknown) or is historical.
    pub fn must_retain_until_resolved(self) -> bool {
        self == Unknown
    }

    /// State a job takes when found in a restored archive. Restore never
    /// produces anything executable (I05): pending work is cancelled, uncertain
    /// work stays Unknown for reconciliation.
    pub fn after_restore(self) -> JobState {
        match self {
            Proposed | AwaitingApproval | Authorized => Cancelled,
            Dispatching => Unknown,
            other => other,
        }
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("illegal job transition {from:?} -> {to:?}")]
pub struct IllegalTransition {
    pub from: JobState,
    pub to: JobState,
}

/// Apply a transition, returning an error for illegal moves.
pub fn transition(from: JobState, to: JobState) -> Result<JobState, IllegalTransition> {
    if from.can_transition_to(to) {
        Ok(to)
    } else {
        Err(IllegalTransition { from, to })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [JobState; 11] = [
        Proposed,
        AwaitingApproval,
        Authorized,
        Dispatching,
        Succeeded,
        Failed,
        Unknown,
        Denied,
        Rejected,
        Expired,
        Cancelled,
    ];

    #[test]
    fn unknown_never_redispatches() {
        assert!(!Unknown.can_transition_to(Dispatching));
        assert!(!Unknown.can_transition_to(Authorized));
        assert!(!Unknown.is_terminal());
    }

    #[test]
    fn dispatch_requires_authorization() {
        for s in ALL {
            if s.can_transition_to(Dispatching) {
                assert_eq!(s, Authorized);
            }
        }
    }

    #[test]
    fn terminal_states() {
        for s in [Succeeded, Failed, Denied, Rejected, Expired, Cancelled] {
            assert!(s.is_terminal(), "{s:?}");
        }
    }

    #[test]
    fn restore_produces_nothing_executable() {
        for s in ALL {
            let r = s.after_restore();
            assert!(
                !matches!(r, Proposed | AwaitingApproval | Authorized | Dispatching),
                "{s:?} -> {r:?}"
            );
        }
        assert_eq!(Dispatching.after_restore(), Unknown);
    }

    #[test]
    fn illegal_transition_errors() {
        assert_eq!(
            transition(Succeeded, Dispatching),
            Err(IllegalTransition {
                from: Succeeded,
                to: Dispatching
            })
        );
        assert_eq!(transition(Authorized, Dispatching), Ok(Dispatching));
    }

    proptest::proptest! {
        /// Any random walk that reaches Dispatching passed through Authorized
        /// immediately before it, and Succeeded is reached at most once.
        #[test]
        fn random_walks_respect_invariants(choices in proptest::collection::vec(0usize..11, 0..30)) {
            let mut s = Proposed;
            let mut path = vec![s];
            for c in choices {
                if let Ok(n) = transition(s, ALL[c]) { s = n; path.push(s); }
            }
            for w in path.windows(2) {
                if w[1] == Dispatching { proptest::prop_assert_eq!(w[0], Authorized); }
            }
            proptest::prop_assert!(path.iter().filter(|&&x| x == Dispatching).count() <= 1);
        }
    }
}
