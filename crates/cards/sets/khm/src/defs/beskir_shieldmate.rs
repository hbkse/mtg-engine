use crate::helpers::*;
use crate::ids::BESKIR_SHIELDMATE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Beskir Shieldmate: When this creature dies, create a 1/1 white Human Warrior creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BESKIR_SHIELDMATE,
        "Beskir Shieldmate",
        "{1}{W}",
        &["Human", "Warrior"],
        2,
        1,
    )
    .with_ability(
        Ability::when_dies(Effect::create_tokens(
            token("khm", token_ids::HUMAN_WARRIOR_1_1_WHITE),
            1,
        ))
        .with_text("When this creature dies, create a 1/1 white Human Warrior creature token."),
    )
}
