use crate::ids::UTROM_MONITOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Utrom Monitor: Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
// Flying (This creature can't be blocked except by creatures with flying or reach.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UTROM_MONITOR,
        "Utrom Monitor",
        "{4}{U}",
        &["Utrom", "Scientist"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Affinity(
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .you_control(),
    ))
    .with_keywords(&[Keyword::Flying])
}
