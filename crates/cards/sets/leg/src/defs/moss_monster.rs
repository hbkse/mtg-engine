use crate::ids::MOSS_MONSTER;
use mtg_engine_core::card::CardDefinition;

// Moss Monster: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOSS_MONSTER,
        "Moss Monster",
        "{3}{G}{G}",
        &["Elemental"],
        3,
        6,
    )
}
