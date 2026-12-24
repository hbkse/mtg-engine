use crate::helpers::*;
use crate::ids::TIDE_DRIFTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Tide Drifter: Devoid (This card has no color.)
// Other colorless creatures you control get +0/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIDE_DRIFTER,
        "Tide Drifter",
        "{1}{U}",
        &["Eldrazi", "Drone"],
        0,
        5,
    )
    .devoid()
    .with_ability(Ability::anthem(
        creatures_you_control().colorless().other(),
        0,
        1,
    ))
}
