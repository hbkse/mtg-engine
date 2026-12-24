use crate::ids::KREE_SENTINEL;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};

// Kree Sentinel: Reach
// Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KREE_SENTINEL,
        "Kree Sentinel",
        "{4}{R}",
        &["Kree", "Robot", "Villain"],
        5,
        5,
    )
    .also_type(Artifact)
    .with_keywords(&[Reach])
    .with_ability(Ability::typecycling("Basic land", "{2}"))
}
