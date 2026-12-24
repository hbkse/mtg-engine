use crate::ids::LIGHTNING_ELEMENTAL;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::card::CardDefinition;

// Lightning Elemental: Haste (This creature can attack and {T} as soon as it comes under your control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIGHTNING_ELEMENTAL,
        "Lightning Elemental",
        "{3}{R}",
        &["Elemental"],
        4,
        1,
    )
    .with_keywords(&[Haste])
}
