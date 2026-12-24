use crate::helpers::*;
use crate::ids::SALVAGE_DRONE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;

// Salvage Drone: Devoid (This card has no color.)
// Ingest (Whenever this creature deals combat damage to a player, that player exiles the top card of their library.)
// When this creature dies, you may draw a card. If you do, discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SALVAGE_DRONE,
        "Salvage Drone",
        "{U}",
        &["Eldrazi", "Drone"],
        1,
        1,
    )
    .devoid()
    .with_ability(Ability::ingest())
    .with_ability(
        Ability::triggered(Trigger::this_dies(), vec![], may_draw_then_discard())
            .with_text("When this creature dies, you may draw a card. If you do, discard a card."),
    )
}
