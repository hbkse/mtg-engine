use crate::ids::SHARDLESS_AGENT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};

// Shardless Agent: Cascade (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHARDLESS_AGENT,
        "Shardless Agent",
        "{1}{G}{U}",
        &["Human", "Rogue"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::cascade())
}
