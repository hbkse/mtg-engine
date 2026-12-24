use crate::helpers::*;
use crate::ids::JALUM_TOME;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;

// Jalum Tome: {2}, {T}: Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(JALUM_TOME, "Jalum Tome", "{3}")
        .with_subtypes(&["Book"])
        .with_ability(
            Ability::activated(vec![mana("{2}"), Cost::Tap], vec![], loot())
                .with_text("{2}, {T}: Draw a card, then discard a card."),
        )
}
