use crate::ids::IMPOSING_VANTASAUR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Imposing Vantasaur: Vigilance
// Cycling {1}
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IMPOSING_VANTASAUR,
        "Imposing Vantasaur",
        "{5}{W}",
        &["Dinosaur"],
        3,
        6,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::cycling("{1}"))
}
