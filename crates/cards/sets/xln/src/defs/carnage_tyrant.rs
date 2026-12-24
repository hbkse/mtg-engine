use crate::ids::CARNAGE_TYRANT;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Carnage Tyrant: This spell can't be countered.
// Trample, hexproof
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CARNAGE_TYRANT,
        "Carnage Tyrant",
        "{4}{G}{G}",
        &["Dinosaur"],
        7,
        6,
    )
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_keywords(&[Keyword::Trample, Keyword::Hexproof])
}
