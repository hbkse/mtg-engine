use crate::helpers::*;
use crate::ids::FACET_READER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Facet Reader: {1}, {T}: Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FACET_READER,
        "Facet Reader",
        "{1}{U}",
        &["Human", "Wizard"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{1}"), Cost::Tap], vec![], loot())
            .with_text("{1}, {T}: Draw a card, then discard a card."),
    )
}
