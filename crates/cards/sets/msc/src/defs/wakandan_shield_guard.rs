use crate::helpers::*;
use crate::ids::WAKANDAN_SHIELD_GUARD;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Wakandan Shield Guard: When this creature enters, create a 1/1 white Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WAKANDAN_SHIELD_GUARD,
        "Wakandan Shield Guard",
        "{1}{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("msc", token_ids::SOLDIER_1_1_WHITE),
            1,
        ))
        .with_text("When this creature enters, create a 1/1 white Soldier creature token."),
    )
}
