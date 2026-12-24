use crate::helpers::*;
use crate::ids::VOICE_OF_THE_PROVINCES;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Voice of the Provinces: Flying
// When this creature enters, create a 1/1 white Human creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOICE_OF_THE_PROVINCES,
        "Voice of the Provinces",
        "{4}{W}{W}",
        &["Angel"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("avr", token_ids::HUMAN_1_1_WHITE),
            1,
        ))
        .with_text("When this creature enters, create a 1/1 white Human creature token."),
    )
}
