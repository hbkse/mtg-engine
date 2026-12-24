use crate::helpers::*;
use crate::ids::MIMING_SLIME;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};

// Miming Slime: Create an X/X green Ooze creature token, where X is the greatest power among creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MIMING_SLIME, "Miming Slime", "{2}{G}").spell(
        vec![],
        Effect::sized_tokens(
            token("gtc", token_ids::OOZE_X_X_GREEN),
            Amount::Fixed(1),
            Amount::Aggregate {
                over: Objects::Matching(creatures_you_control()),
                what: Aggregate::GreatestPower,
            },
        ),
    )
}
