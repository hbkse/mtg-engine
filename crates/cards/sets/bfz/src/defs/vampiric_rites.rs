use crate::helpers::*;
use crate::ids::VAMPIRIC_RITES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Vampiric Rites: {1}{B}, Sacrifice a creature: You gain 1 life and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(VAMPIRIC_RITES, "Vampiric Rites", "{B}").with_ability(
        Ability::activated(
            vec![
                mana("{1}{B}"),
                Cost::SacrificeMatching(creatures_you_control()),
            ],
            vec![],
            Effect::seq(vec![Effect::gain_life(1), Effect::draw(1)]),
        )
        .with_text("{1}{B}, Sacrifice a creature: You gain 1 life and draw a card."),
    )
}
