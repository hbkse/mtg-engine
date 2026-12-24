//! Afterlife (rule 702.135): a triggered ability, built from a "put into a
//! graveyard from the battlefield" trigger and `Effect::CreateTokens`;
//! nothing in the engine knows about it. "Afterlife N" means "When this
//! permanent is put into a graveyard from the battlefield, create N 1/1
//! white and black Spirit creature tokens with flying" (702.135a); the
//! ability's controller is the permanent's controller as it last existed
//! (603.3a, 113.7a). Each instance is its own triggered ability, so several
//! trigger separately (702.135b): a card with two instances writes the
//! builder twice.

use crate::ability::{Ability, Trigger};
use crate::card::OracleId;
use crate::effect::{Amount, Effect, PlayerRef};
use crate::registry;
use crate::target::{FilterZone, ObjectFilter};

/// The 1/1 white and black Spirit creature token with flying's oracle id
/// (`cards::token_ids::SPIRIT_1_1_WHITE_BLACK`; the test suite checks they
/// agree). Its definition is with the other tokens, in the cards crate.
pub const SPIRIT: OracleId = OracleId::from_static("18ef473d-f958-4bff-8045-154f6adc6b04");

impl Ability {
    /// Afterlife N (rule 702.135a).
    pub fn afterlife(n: u32) -> Ability {
        let tokens = if n == 1 {
            "a 1/1 white and black Spirit creature token".to_string()
        } else {
            format!(
                "{} 1/1 white and black Spirit creature tokens",
                super::number_word(n as i32)
            )
        };
        Self::triggered(
            Trigger::put_into_graveyard_from(
                ObjectFilter::attached_self(),
                FilterZone::Battlefield,
            ),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                registry::token(&SPIRIT).expect("the Spirit token (a compiled token)"),
                Amount::Fixed(n as i32),
            ),
        )
        .with_text(&format!(
            "Afterlife {n} (When this creature dies, create {tokens} with flying.)"
        ))
    }
}
