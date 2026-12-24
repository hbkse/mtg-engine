use crate::ids::TOPIARY_PANTHER;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::CardDefinition;

// Topiary Panther: Trample
// Basic landcycling {1}{G} ({1}{G}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOPIARY_PANTHER,
        "Topiary Panther",
        "{4}{G}{G}",
        &["Plant", "Cat"],
        6,
        5,
    )
    .with_keywords(&[Trample])
    .with_ability(Ability::typecycling("Basic land", "{1}{G}"))
}
