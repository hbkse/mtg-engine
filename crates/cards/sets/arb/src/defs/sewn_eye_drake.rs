use crate::ids::SEWN_EYE_DRAKE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Sewn-Eye Drake: Flying, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEWN_EYE_DRAKE,
        "Sewn-Eye Drake",
        "{2}{U/R}{B}",
        &["Zombie", "Drake"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
}
