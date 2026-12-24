use crate::helpers::*;
use crate::ids::FUTURIST_FORGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Futurist Forge: When this artifact enters, draw a card.
// {3}{U}, Sacrifice this artifact: Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FUTURIST_FORGE, "Futurist Forge", "{1}{U}")
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this artifact enters, draw a card."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}{U}"), Cost::SacrificeThis],
                vec![],
                Effect::draw(2),
            )
            .with_text("{3}{U}, Sacrifice this artifact: Draw two cards."),
        )
}
