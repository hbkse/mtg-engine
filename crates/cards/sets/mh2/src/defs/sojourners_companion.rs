use crate::helpers::*;
use crate::ids::SOJOURNERS_COMPANION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};

// Sojourner's Companion: Affinity for artifacts
// Artifact landcycling {2} ({2}, Discard this card: Search your library for an artifact land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOJOURNERS_COMPANION,
        "Sojourner's Companion",
        "{7}",
        &["Salamander"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Affinity(artifact()))
    .with_ability(Ability::typecycling("Artifact land", "{2}"))
}
