use crate::helpers::*;
use crate::ids::GREED;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Greed: {B}, Pay 2 life: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GREED, "Greed", "{3}{B}").with_ability(
        Ability::activated(vec![mana("{B}"), Cost::PayLife(2)], vec![], Effect::draw(1))
            .with_text("{B}, Pay 2 life: Draw a card."),
    )
}
