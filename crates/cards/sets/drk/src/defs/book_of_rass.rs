use crate::helpers::*;
use crate::ids::BOOK_OF_RASS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Book of Rass: {2}, Pay 2 life: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BOOK_OF_RASS, "Book of Rass", "{6}")
        .with_subtypes(&["Book"])
        .with_ability(
            Ability::activated(vec![mana("{2}"), Cost::PayLife(2)], vec![], Effect::draw(1))
                .with_text("{2}, Pay 2 life: Draw a card."),
        )
}
