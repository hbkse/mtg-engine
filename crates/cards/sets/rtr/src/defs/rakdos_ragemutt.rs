use crate::ids::RAKDOS_RAGEMUTT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Rakdos Ragemutt: Lifelink, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAKDOS_RAGEMUTT,
        "Rakdos Ragemutt",
        "{3}{B}{R}",
        &["Elemental", "Dog"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Lifelink, Keyword::Haste])
}
