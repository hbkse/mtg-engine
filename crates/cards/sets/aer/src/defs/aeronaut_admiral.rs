use crate::ids::AERONAUT_ADMIRAL;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Aeronaut Admiral: Flying
// Vehicles you control have flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AERONAUT_ADMIRAL,
        "Aeronaut Admiral",
        "{3}{W}",
        &["Human", "Pilot"],
        3,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::grant(
        ObjectFilter::permanent().subtype("Vehicle").you_control(),
        Flying,
    ))
}
