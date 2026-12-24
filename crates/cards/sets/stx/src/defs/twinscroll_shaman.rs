use crate::ids::TWINSCROLL_SHAMAN;
use mtg_engine_core::ability::Keyword::DoubleStrike;
use mtg_engine_core::card::CardDefinition;

// Twinscroll Shaman: Double strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TWINSCROLL_SHAMAN,
        "Twinscroll Shaman",
        "{2}{R}",
        &["Dwarf", "Shaman"],
        1,
        2,
    )
    .with_keywords(&[DoubleStrike])
}
