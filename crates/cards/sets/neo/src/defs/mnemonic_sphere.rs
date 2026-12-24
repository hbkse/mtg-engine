use crate::helpers::*;
use crate::ids::MNEMONIC_SPHERE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Mnemonic Sphere: {1}{U}, Sacrifice this artifact: Draw two cards.
// Channel — {U}, Discard this card: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MNEMONIC_SPHERE, "Mnemonic Sphere", "{1}{U}")
        .with_ability(
            Ability::activated(
                vec![mana("{1}{U}"), Cost::SacrificeThis],
                vec![],
                Effect::draw(2),
            )
            .with_text("{1}{U}, Sacrifice this artifact: Draw two cards."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{U}"), Cost::DiscardThis],
                vec![],
                Effect::draw(1),
            )
            .with_text("Channel — {U}, Discard this card: Draw a card."),
        )
}
