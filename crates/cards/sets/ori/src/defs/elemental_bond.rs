use crate::helpers::*;
use crate::ids::ELEMENTAL_BOND;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Elemental Bond: Whenever a creature you control with power 3 or greater enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ELEMENTAL_BOND, "Elemental Bond", "{2}{G}").with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().min_power(3)),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a creature you control with power 3 or greater enters, draw a card."),
    )
}
