use crate::ids::KOTHS_COURIER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Koth's Courier: Forestwalk (This creature can't be blocked as long as defending player controls a Forest.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOTHS_COURIER,
        "Koth's Courier",
        "{1}{R}{R}",
        &["Human", "Rogue"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Forestwalk])
}
