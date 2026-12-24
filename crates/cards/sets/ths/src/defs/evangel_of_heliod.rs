use crate::helpers::*;
use crate::ids::EVANGEL_OF_HELIOD;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::Color;

// Evangel of Heliod: When this creature enters, create a number of 1/1 white Soldier creature tokens equal to your devotion to white. (Each {W} in the mana costs of permanents you control counts toward your devotion to white.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EVANGEL_OF_HELIOD,
        "Evangel of Heliod",
        "{4}{W}{W}",
        &["Human", "Cleric"],
        1,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens_for(
            PlayerRef::Controller,
            token("ths", token_ids::SOLDIER_1_1_WHITE),
            Amount::Devotion(vec![Color::White]),
        ))
        .with_text("When this creature enters, create a number of 1/1 white Soldier creature tokens equal to your devotion to white. (Each {W} in the mana costs of permanents you control counts toward your devotion to white.)"),
    )
}
