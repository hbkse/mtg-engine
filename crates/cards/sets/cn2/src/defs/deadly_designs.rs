use crate::helpers::*;
use crate::ids::DEADLY_DESIGNS;
use mtg_engine_core::ability::{Ability, Activator, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Deadly Designs: {2}: Put a plot counter on this enchantment. Any player may activate this ability.
// When there are five or more plot counters on this enchantment, sacrifice it. If you do, destroy up to two target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DEADLY_DESIGNS, "Deadly Designs", "{1}{B}")
        .with_ability(
            Ability::activated(
                vec![mana("{2}")],
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: named("plot"),
                    count: Amount::Fixed(1),
                },
            )
            .activated_by(Activator::AnyPlayer)
            .with_text("{2}: Put a plot counter on this enchantment. Any player may activate this ability."),
        )
        .with_ability(
            Ability::triggered(
                // A state trigger (rule 603.8).
                Trigger::State(Condition::AmountAtLeast {
                    amount: counters_on_this(named("plot")),
                    n: 5,
                }),
                vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
                Effect::seq(vec![
                    // Rule 701.21a: a player who no longer controls it can't
                    // sacrifice it.
                    Effect::sacrifice(Objects::This).named("sacrificed"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("sacrificed"),
                            n: 1,
                        },
                        Effect::Destroy(Objects::EachTarget),
                    ),
                ]),
            )
            .with_text("When there are five or more plot counters on this enchantment, sacrifice it. If you do, destroy up to two target creatures."),
        )
}
