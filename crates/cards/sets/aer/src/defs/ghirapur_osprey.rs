use crate::ids::GHIRAPUR_OSPREY;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;

// Ghirapur Osprey: Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHIRAPUR_OSPREY,
        "Ghirapur Osprey",
        "{2}{W}",
        &["Bird"],
        2,
        2,
    )
    .with_keywords(&[Flying])
}
