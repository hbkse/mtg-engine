use crate::helpers::*;
use crate::ids::UNDERWORLD_HERMIT;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::Color;

// Underworld Hermit: When this creature enters, create a number of 1/1 green Squirrel creature tokens equal to your devotion to black. (Each {B} in the mana costs of permanents you control counts toward your devotion to black.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(UNDERWORLD_HERMIT, "Underworld Hermit", "{4}{B}{B}", &["Human", "Peasant"], 3, 3)
        .with_ability(
            Ability::when_enters(Effect::create_tokens_for(
                PlayerRef::Controller,
                token("mh2", token_ids::SQUIRREL),
                Amount::Devotion(vec![Color::Black]),
            ))
            .with_text("When this creature enters, create a number of 1/1 green Squirrel creature tokens equal to your devotion to black. (Each {B} in the mana costs of permanents you control counts toward your devotion to black.)"),
        )
}
