//! Incubate (keyword action 701.53): create an Incubator token that enters
//! with +1/+1 counters on it.
//!
//! How it's built: `Effect::incubate(n)` is `CreateTokens` of the
//! Incubator token with N +1/+1 counters it enters with (701.53a, 122.6a:
//! they're put on it as it enters, so "that many plus one" effects add
//! to them; incubate 0 still creates the token, with no counters). The
//! token is a double-faced token (111.10i, 701.53b), defined with the
//! other tokens in the cards crate: an Incubator artifact with "{2}:
//! Transform this token." whose back face is a 0/0 Phyrexian artifact
//! creature; transforming it is `mechanics::double_faced` (701.27a: the
//! permanent it represents is a double-faced token).

use crate::card::OracleId;
use crate::effect::{Amount, Effect};
use crate::object::CounterKind;
use crate::registry;

/// The Incubator // Phyrexian token's oracle id
/// (`cards::token_ids::INCUBATOR_PHYREXIAN`; the test suite checks they
/// agree). Its definition is with the other tokens, in the cards crate.
pub const INCUBATOR: OracleId = OracleId::from_static("dd3bf75e-9ef0-4ded-9b65-1a60a78a6253");

impl Effect {
    /// Incubate N (rule 701.53a): "Create an Incubator token that enters
    /// the battlefield with N +1/+1 counters on it", N computed as it
    /// resolves (608.2h).
    pub fn incubate(n: Amount) -> Effect {
        Effect::create_tokens(
            registry::token(&INCUBATOR).expect("the Incubator token (a compiled token)"),
            1,
        )
        .entering_with_counters(CounterKind::PlusOnePlusOne, n)
    }
}
