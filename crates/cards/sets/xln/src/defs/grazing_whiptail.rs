use crate::ids::GRAZING_WHIPTAIL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Grazing Whiptail: Reach
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAZING_WHIPTAIL,
        "Grazing Whiptail",
        "{2}{G}{G}",
        &["Dinosaur"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Reach])
}
