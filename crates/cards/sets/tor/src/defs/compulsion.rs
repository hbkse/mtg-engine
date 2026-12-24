use crate::helpers::*;
use crate::ids::COMPULSION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Compulsion: {1}{U}, Discard a card: Draw a card.
// {1}{U}, Sacrifice this enchantment: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(COMPULSION, "Compulsion", "{1}{U}")
        .with_ability(
            Ability::activated(
                vec![mana("{1}{U}"), Cost::DiscardCard],
                vec![],
                Effect::draw(1),
            )
            .with_text("{1}{U}, Discard a card: Draw a card."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}{U}"), Cost::SacrificeThis],
                vec![],
                Effect::draw(1),
            )
            .with_text("{1}{U}, Sacrifice this enchantment: Draw a card."),
        )
}
