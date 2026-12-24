use crate::ids::SAVAGE_LAND_DINOSAUR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Savage Land Dinosaur: Trample
// Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAVAGE_LAND_DINOSAUR,
        "Savage Land Dinosaur",
        "{4}{G}{G}",
        &["Dinosaur"],
        7,
        6,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::typecycling("Basic land", "{2}"))
}
