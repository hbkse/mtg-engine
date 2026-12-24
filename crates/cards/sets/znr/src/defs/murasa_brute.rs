use crate::ids::MURASA_BRUTE;
use mtg_engine_core::card::CardDefinition;

// Murasa Brute:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MURASA_BRUTE,
        "Murasa Brute",
        "{2}{G}",
        &["Troll", "Warrior"],
        3,
        3,
    )
}
