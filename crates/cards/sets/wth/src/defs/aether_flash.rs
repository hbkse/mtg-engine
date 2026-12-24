use crate::ids::AETHER_FLASH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, That};
use mtg_engine_core::target::ObjectFilter;

// Aether Flash: Whenever a creature enters, this enchantment deals 2 damage to it.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AETHER_FLASH, "Aether Flash", "{2}{R}{R}").with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature()),
            vec![],
            Effect::damage(2, That::Triggering),
        )
        .with_text("Whenever a creature enters, this enchantment deals 2 damage to it."),
    )
}
