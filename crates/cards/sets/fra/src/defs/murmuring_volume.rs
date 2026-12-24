use crate::helpers::*;
use crate::ids::MURMURING_VOLUME;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::*;

// Murmuring Volume: {T}: Add one mana of any color. {2}, {T}, Discard a card: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MURMURING_VOLUME, "Murmuring Volume", "{3}")
        .with_subtypes(&["Book"])
        .with_ability(Ability::tap_for_mana_of_choice(&[
            White, Blue, Black, Red, Green,
        ]))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::DiscardCard],
                vec![],
                Effect::draw(1),
            )
            .with_text("{2}, {T}, Discard a card: Draw a card."),
        )
}
