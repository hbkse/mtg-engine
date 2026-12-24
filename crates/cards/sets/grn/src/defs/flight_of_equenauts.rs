use crate::ids::FLIGHT_OF_EQUENAUTS;
use mtg_engine_core::ability::Keyword::{Convoke, Flying};
use mtg_engine_core::card::CardDefinition;

// Flight of Equenauts: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLIGHT_OF_EQUENAUTS,
        "Flight of Equenauts",
        "{7}{W}",
        &["Human", "Knight"],
        4,
        5,
    )
    .with_keywords(&[Convoke, Flying])
}
