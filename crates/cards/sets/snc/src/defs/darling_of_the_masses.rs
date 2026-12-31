use crate::helpers::*;
use crate::ids::DARLING_OF_THE_MASSES;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Darling of the Masses: Other Citizens you control get +1/+0.
// Whenever this creature attacks, create a 1/1 green and white Citizen creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARLING_OF_THE_MASSES,
        "Darling of the Masses",
        "{2}{G}{W}",
        &["Elf", "Citizen"],
        2,
        4,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .subtype("Citizen")
            .you_control()
            .other(),
        1,
        0,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::create_tokens(token("snc", token_ids::CITIZEN_1_1_WHITE_GREEN), 1),
        )
        .with_text(
            "Whenever this creature attacks, create a 1/1 green and white Citizen creature token.",
        ),
    )
}
