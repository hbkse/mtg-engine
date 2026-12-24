use crate::helpers::*;
use crate::ids::SKYLINE_DESPOT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};

// Skyline Despot: Flying
// When this creature enters, you become the monarch.
// At the beginning of your upkeep, if you're the monarch, create a 5/5 red Dragon creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYLINE_DESPOT,
        "Skyline Despot",
        "{5}{R}{R}",
        &["Dragon"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::become_monarch(PlayerRef::Controller)).with_text("When this creature enters, you become the monarch."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::you_are_the_monarch(),
            vec![],
            Effect::create_tokens(token("cn2", token_ids::DRAGON_5_5_RED), 1),
        )
        .with_text("At the beginning of your upkeep, if you're the monarch, create a 5/5 red Dragon creature token with flying."),
    )
}
