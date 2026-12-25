//! Endure (keyword action 701.63): `Effect::Endure`. The permanent's
//! controller chooses as it resolves between N +1/+1 counters on it and an
//! N/N white Spirit creature token (701.63a), an `EffectChoice::ChoiceOf`
//! between those two instructions; one that has left the battlefield
//! can't get counters, so its controller as it last existed (113.7a)
//! creates the token. Endure 0 does nothing (701.63b).

use crate::card::{CardDefinition, OracleId};
use crate::effect::{Amount, Effect, Objects};
use crate::state::GameState;

/// The X/X white Spirit creature token's oracle id
/// (`cards::token_ids::SPIRIT_X_X_WHITE`; the test suite checks they
/// agree). Its definition is with the other tokens, in the cards crate.
pub const SPIRIT: OracleId = OracleId::from_static("e1bcaae8-7409-4af2-a3e3-f21510b51694");

/// What an instruction to endure brings into the game.
pub(crate) const BROUGHT_IN: &[OracleId] = &[SPIRIT];

/// Rule 701.63a: the N/N white Spirit creature token (111.4: the effect
/// creating it sets its size).
pub(crate) fn spirit(s: &mut GameState, n: i32) -> Option<CardDefinition> {
    let mut token = CardDefinition::clone(&*s.definition(&SPIRIT)?);
    token.power = Some(n);
    token.toughness = Some(n);
    Some(token)
}

impl Effect {
    /// "[It] endures N" (rule 701.63a), for the first permanent `what`
    /// denotes; N is computed as it resolves (608.2h).
    pub fn endure(what: Objects, n: Amount) -> Effect {
        Effect::Endure { what, n }
    }
}
