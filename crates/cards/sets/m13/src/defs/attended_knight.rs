use crate::helpers::*;
use crate::ids::ATTENDED_KNIGHT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Attended Knight: First strike
// When this creature enters, create a 1/1 white Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ATTENDED_KNIGHT,
        "Attended Knight",
        "{2}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_keywords(&[FirstStrike])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("m13", token_ids::SOLDIER_1_1_WHITE),
            1,
        ))
        .with_text("When this creature enters, create a 1/1 white Soldier creature token."),
    )
}
