use crate::helpers::*;
use crate::ids::BEARS_COMPANION;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Bear's Companion: When this creature enters, create a 4/4 green Bear creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BEARS_COMPANION,
        "Bear's Companion",
        "{2}{G}{U}{R}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("ktk", token_ids::BEAR_4_4_GREEN),
            1,
        ))
        .with_text("When this creature enters, create a 4/4 green Bear creature token."),
    )
}
