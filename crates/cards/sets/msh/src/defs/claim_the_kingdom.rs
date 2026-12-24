use crate::helpers::*;
use crate::ids::CLAIM_THE_KINGDOM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Claim the Kingdom: Landfall — Whenever a land you control enters, put a +1/+1 counter on target creature you control and a plan counter on this enchantment.
// When the fourth plan counter is put on this enchantment, sacrifice it. When you do, put an indestructible counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CLAIM_THE_KINGDOM, "Claim the Kingdom", "{1}{G}")
        .with_subtypes(&["Plan"])
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![TargetSpec::creature().you_control()],
                Effect::seq(vec![
                    plus_counter(0),
                    put_counters(Objects::This, named("plan"), 1),
                ]),
            )
            .with_text("Landfall — Whenever a land you control enters, put a +1/+1 counter on target creature you control and a plan counter on this enchantment."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::nth_counter_put(ObjectFilter::attached_self(), named("plan"), 4),
                vec![],
                Effect::seq(vec![
                    Effect::sacrifice(Objects::This),
                    Effect::when(
                        Condition::YouSacrificedThisWay,
                        Effect::ReflexiveTrigger {
                            targets: vec![TargetSpec::creature().you_control()],
                            effect: Box::new(put_counters(
                                Objects::Target(0),
                                named("indestructible"),
                                1,
                            )),
                        },
                    ),
                ]),
            )
            .with_text("When the fourth plan counter is put on this enchantment, sacrifice it. When you do, put an indestructible counter on target creature you control."),
        )
}
