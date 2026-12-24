use crate::ids::SHARDLESS_OUTLANDER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};

// Shardless Outlander: Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)
// Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHARDLESS_OUTLANDER,
        "Shardless Outlander",
        "{7}",
        &["Construct", "Scout"],
        6,
        5,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::typecycling("Basic land", "{2}"))
}
