use crate::helpers::*;
use crate::ids::DAYSQUAD_MARSHAL;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Daysquad Marshal: When this creature enters, create a 1/1 white Human Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAYSQUAD_MARSHAL,
        "Daysquad Marshal",
        "{3}{W}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("iko", token_ids::HUMAN_SOLDIER_1_1_WHITE),
            1,
        ))
        .with_text("When this creature enters, create a 1/1 white Human Soldier creature token."),
    )
}
