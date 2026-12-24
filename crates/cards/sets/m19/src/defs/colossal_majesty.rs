use crate::helpers::*;
use crate::ids::COLOSSAL_MAJESTY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Colossal Majesty: At the beginning of your upkeep, if you control a creature with power 4 or greater, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(COLOSSAL_MAJESTY, "Colossal Majesty", "{2}{G}").with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(Trigger::your_upkeep(), ferocious(), vec![], Effect::draw(1))
            .with_text("At the beginning of your upkeep, if you control a creature with power 4 or greater, draw a card."),
    )
}
