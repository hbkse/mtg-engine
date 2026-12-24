use crate::helpers::*;
use crate::ids::GOBLIN_PICKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Goblin Picker: {R}, {T}, Discard a card: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOBLIN_PICKER, "Goblin Picker", "{1}{R}", &["Goblin"], 2, 2)
        .with_ability(
            Ability::activated(
                vec![mana("{R}"), Cost::Tap, Cost::DiscardCard],
                vec![],
                Effect::draw(1),
            )
            .with_text("{R}, {T}, Discard a card: Draw a card."),
        )
}
