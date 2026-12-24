use crate::ids::BRAMBLEWEFT_BEHEMOTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Brambleweft Behemoth: Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRAMBLEWEFT_BEHEMOTH,
        "Brambleweft Behemoth",
        "{4}{G}{G}",
        &["Elemental"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Trample])
}
