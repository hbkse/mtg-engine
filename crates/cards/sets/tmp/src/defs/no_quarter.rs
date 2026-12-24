use crate::ids::NO_QUARTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// No Quarter: Whenever a creature becomes blocked by a creature with lesser power, destroy the blocking creature.
// Whenever a creature blocks a creature with lesser power, destroy the attacking creature.
pub fn card() -> CardDefinition {
    let lesser_power = || {
        ObjectFilter::creature().max_power_amount(Amount::Minus(
            Box::new(Amount::Quantity {
                of: Objects::TriggeringOther,
                what: Quantity::Power,
            }),
            Box::new(Amount::Fixed(1)),
        ))
    };
    CardDefinition::enchantment(NO_QUARTER, "No Quarter", "{3}{R}")
        // Rules 509.3b / 509.3d / 509.3f: judged as blockers are declared.
        .with_ability(
            Ability::triggered(
                Trigger::BecomesBlocked {
                    what: ObjectFilter::creature(),
                    each_creature: true,
                    by: Some(lesser_power()),
                },
                vec![],
                Effect::Destroy(Objects::Triggering),
            )
            .with_text("Whenever a creature becomes blocked by a creature with lesser power, destroy the blocking creature."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::Blocks {
                    what: ObjectFilter::creature(),
                    each_creature: true,
                    blocked: Some(lesser_power()),
                },
                vec![],
                Effect::Destroy(Objects::Triggering),
            )
            .with_text("Whenever a creature blocks a creature with lesser power, destroy the attacking creature."),
        )
}
