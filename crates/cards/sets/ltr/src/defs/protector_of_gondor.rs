use crate::helpers::*;
use crate::ids::PROTECTOR_OF_GONDOR;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Protector of Gondor: When this creature enters, create a 1/1 white Human Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROTECTOR_OF_GONDOR,
        "Protector of Gondor",
        "{3}{W}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("ltr", token_ids::HUMAN_SOLDIER_1_1_WHITE),
            1,
        ))
        .with_text("When this creature enters, create a 1/1 white Human Soldier creature token."),
    )
}
