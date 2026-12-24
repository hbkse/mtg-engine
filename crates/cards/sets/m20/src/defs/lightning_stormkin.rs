use crate::ids::LIGHTNING_STORMKIN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Lightning Stormkin: Flying
// Haste (This creature can attack and {T} as soon as it comes under your control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIGHTNING_STORMKIN,
        "Lightning Stormkin",
        "{U}{R}",
        &["Elemental", "Wizard"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
}
