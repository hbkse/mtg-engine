use crate::ids::MEMORY_GUARDIAN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Memory Guardian: Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MEMORY_GUARDIAN,
        "Memory Guardian",
        "{4}{U}",
        &["Robot", "Artificer"],
        3,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Affinity(
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .you_control(),
    ))
    .with_keywords(&[Keyword::Flying])
}
