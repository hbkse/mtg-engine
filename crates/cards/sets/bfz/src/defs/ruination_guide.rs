use crate::helpers::*;
use crate::ids::RUINATION_GUIDE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Ruination Guide: Devoid (This card has no color.)
// Ingest (Whenever this creature deals combat damage to a player, that player exiles the top card of their library.)
// Other colorless creatures you control get +1/+0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUINATION_GUIDE,
        "Ruination Guide",
        "{2}{U}",
        &["Eldrazi", "Drone"],
        3,
        2,
    )
    .devoid()
    .with_ability(Ability::ingest())
    .with_ability(Ability::anthem(
        creatures_you_control().colorless().other(),
        1,
        0,
    ))
}
