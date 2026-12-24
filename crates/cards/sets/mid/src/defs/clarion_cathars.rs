use crate::helpers::*;
use crate::ids::CLARION_CATHARS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Clarion Cathars: When this creature enters, create a 1/1 white Human creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLARION_CATHARS,
        "Clarion Cathars",
        "{3}{W}",
        &["Human", "Knight"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("mid", token_ids::HUMAN_1_1_WHITE),
            1,
        ))
        .with_text("When this creature enters, create a 1/1 white Human creature token."),
    )
}
