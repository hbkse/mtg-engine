use crate::helpers::*;
use crate::ids::WATCHFUL_GIANT;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Watchful Giant: When this creature enters, create a 1/1 white Human creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WATCHFUL_GIANT,
        "Watchful Giant",
        "{5}{W}",
        &["Giant", "Soldier"],
        3,
        6,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("rna", token_ids::HUMAN_1_1_WHITE),
            1,
        ))
        .with_text("When this creature enters, create a 1/1 white Human creature token."),
    )
}
