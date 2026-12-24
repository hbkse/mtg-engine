use crate::helpers::*;
use crate::ids::SILVERGILL_PEDDLER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Silvergill Peddler: Whenever this creature becomes tapped, draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILVERGILL_PEDDLER,
        "Silvergill Peddler",
        "{2}{U}",
        &["Merfolk", "Citizen"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            loot(),
        )
        .with_text("Whenever this creature becomes tapped, draw a card, then discard a card."),
    )
}
