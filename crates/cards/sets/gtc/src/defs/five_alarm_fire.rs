use crate::helpers::*;
use crate::ids::FIVE_ALARM_FIRE;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::TargetSpec;

// Five-Alarm Fire: Whenever a creature you control deals combat damage, put a blaze counter on this enchantment.
// Remove five blaze counters from this enchantment: It deals 5 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FIVE_ALARM_FIRE, "Five-Alarm Fire", "{1}{R}{R}")
        .with_ability(
            Ability::triggered(
                // Rules 510.2, 603.2c: once for each creature, on all the
                // combat damage it dealt in the step.
                Trigger::On(
                    EventFilter::new(EventKind::SourceDealtDamage)
                        .source(creatures_you_control())
                        .with(EventPredicate::Combat(true)),
                ),
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: named("blaze"),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("Whenever a creature you control deals combat damage, put a blaze counter on this enchantment."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::RemoveCounters {
                    counter: named("blaze"),
                    count: 5,
                }],
                vec![TargetSpec::any_target()],
                Effect::damage(5, 0),
            )
            .with_text("Remove five blaze counters from this enchantment: It deals 5 damage to any target."),
        )
}
