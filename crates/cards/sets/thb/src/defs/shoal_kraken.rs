use crate::helpers::*;
use crate::ids::SHOAL_KRAKEN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Shoal Kraken: Constellation — Whenever an enchantment you control enters, you may draw a card. If you do, discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHOAL_KRAKEN,
        "Shoal Kraken",
        "{4}{U}",
        &["Kraken"],
        3,
        5,
    )
    .with_ability(
        Ability::triggered(constellation(), vec![], may_draw_then_discard())
            .with_text("Constellation — Whenever an enchantment you control enters, you may draw a card. If you do, discard a card."),
    )
}
