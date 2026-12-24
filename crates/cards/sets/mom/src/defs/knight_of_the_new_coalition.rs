use crate::helpers::*;
use crate::ids::KNIGHT_OF_THE_NEW_COALITION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Knight of the New Coalition: Vigilance
// When this creature enters, create a 2/2 white and blue Knight creature token with vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHT_OF_THE_NEW_COALITION,
        "Knight of the New Coalition",
        "{3}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("mom", token_ids::KNIGHT_2_2_WHITE_BLUE),
            1,
        ))
        .with_text("When this creature enters, create a 2/2 white and blue Knight creature token with vigilance."),
    )
}
