use crate::helpers::*;
use crate::ids::REVERENT_HOPLITE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::Color;

// Reverent Hoplite: When this creature enters, create a number of 1/1 white Human Soldier creature tokens equal to your devotion to white.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REVERENT_HOPLITE,
        "Reverent Hoplite",
        "{4}{W}",
        &["Human", "Soldier"],
        1,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens_for(
            PlayerRef::Controller,
            token("thb", token_ids::HUMAN_SOLDIER_1_1_WHITE),
            Amount::Devotion(vec![Color::White]),
        ))
        .with_text("When this creature enters, create a number of 1/1 white Human Soldier creature tokens equal to your devotion to white."),
    )
}
