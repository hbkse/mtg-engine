use crate::helpers::*;
use crate::ids::ABHORRENT_OVERLORD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Abhorrent Overlord: Flying
// When this creature enters, create a number of 1/1 black Harpy creature tokens with flying equal to your devotion to black. (Each {B} in the mana costs of permanents you control counts toward your devotion to black.)
// At the beginning of your upkeep, sacrifice a creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ABHORRENT_OVERLORD,
        "Abhorrent Overlord",
        "{5}{B}{B}",
        &["Demon"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::create_tokens_for(
            PlayerRef::Controller,
            token("ths", token_ids::HARPY),
            Amount::Devotion(vec![Color::Black]),
        ))
        .with_text("When this creature enters, create a number of 1/1 black Harpy creature tokens with flying equal to your devotion to black."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of your upkeep, sacrifice a creature."),
    )
}
