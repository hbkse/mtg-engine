use crate::ids::CULLING_DRONE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Culling Drone: Devoid (This card has no color.)
// Ingest (Whenever this creature deals combat damage to a player, that player exiles the top card of their library.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CULLING_DRONE,
        "Culling Drone",
        "{1}{B}",
        &["Eldrazi", "Drone"],
        2,
        2,
    )
    .devoid()
    .with_ability(Ability::ingest())
}
