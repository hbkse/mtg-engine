use crate::ids::POWERSTONE_MINEFIELD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, That};
use mtg_engine_core::target::ObjectFilter;

// Powerstone Minefield: Whenever a creature attacks or blocks, this enchantment deals 2 damage to it.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(POWERSTONE_MINEFIELD, "Powerstone Minefield", "{2}{R}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::attacks(ObjectFilter::creature()),
                    // Rule 509.3a: once for each blocking creature.
                    Trigger::Blocks {
                        what: ObjectFilter::creature(),
                        each_creature: false,
                        blocked: None,
                    },
                ]),
                vec![],
                Effect::damage(2, That::Triggering),
            )
            .with_text(
                "Whenever a creature attacks or blocks, this enchantment deals 2 damage to it.",
            ),
        )
}
