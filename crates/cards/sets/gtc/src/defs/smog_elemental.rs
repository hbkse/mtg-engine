use crate::ids::SMOG_ELEMENTAL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Smog Elemental: Flying
// Creatures with flying your opponents control get -1/-1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SMOG_ELEMENTAL,
        "Smog Elemental",
        "{4}{B}{B}",
        &["Elemental"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::anthem(
        ObjectFilter::creature()
            .with_keyword(Keyword::Flying)
            .opponent_controls(),
        -1,
        -1,
    ))
}
