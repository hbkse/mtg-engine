use crate::helpers::*;
use crate::ids::SHIPWRECK_LOOTER;
use mtg_engine_core::card::*;

// Shipwreck Looter: Raid — When this creature enters, if you attacked this turn, you may draw a card. If you do, discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHIPWRECK_LOOTER,
        "Shipwreck Looter",
        "{1}{U}",
        &["Human", "Pirate"],
        2,
        1,
    )
    .with_ability(
        raid_etb(may_draw_then_discard())
            .with_text("Raid — When this creature enters, if you attacked this turn, you may draw a card. If you do, discard a card."),
    )
}
