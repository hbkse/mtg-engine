use crate::ids::OVERWHELMING_INSTINCT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Overwhelming Instinct: Whenever you attack with three or more creatures, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OVERWHELMING_INSTINCT, "Overwhelming Instinct", "{2}{G}")
        .with_ability(
            Ability::triggered(Trigger::attack(Who::You, 3), vec![], Effect::draw(1))
                .with_text("Whenever you attack with three or more creatures, draw a card."),
        )
}
