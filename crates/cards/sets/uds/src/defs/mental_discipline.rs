use crate::helpers::*;
use crate::ids::MENTAL_DISCIPLINE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Mental Discipline: {1}{U}, Discard a card: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MENTAL_DISCIPLINE, "Mental Discipline", "{1}{U}{U}").with_ability(
        Ability::activated(
            vec![mana("{1}{U}"), Cost::DiscardCard],
            vec![],
            Effect::draw(1),
        )
        .with_text("{1}{U}, Discard a card: Draw a card."),
    )
}
