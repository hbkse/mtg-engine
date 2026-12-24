use crate::ids::MILITARY_INTELLIGENCE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Military Intelligence: Whenever you attack with two or more creatures, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MILITARY_INTELLIGENCE, "Military Intelligence", "{1}{U}")
        .with_ability(
            Ability::triggered(Trigger::attack(Who::You, 2), vec![], Effect::draw(1))
                .with_text("Whenever you attack with two or more creatures, draw a card."),
        )
}
