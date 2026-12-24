use crate::ids::JUNGLE_BARRIER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Jungle Barrier: Defender (This creature can't attack.)
// When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JUNGLE_BARRIER,
        "Jungle Barrier",
        "{2}{G}{U}",
        &["Plant", "Wall"],
        2,
        6,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this creature enters, draw a card."),
    )
}
