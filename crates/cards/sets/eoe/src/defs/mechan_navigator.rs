use crate::helpers::*;
use crate::ids::MECHAN_NAVIGATOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Mechan Navigator: Whenever this creature becomes tapped, draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MECHAN_NAVIGATOR,
        "Mechan Navigator",
        "{1}{U}",
        &["Robot", "Pilot"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            loot(),
        )
        .with_text("Whenever this creature becomes tapped, draw a card, then discard a card."),
    )
}
