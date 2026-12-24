use crate::ids::RED_HULK;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Red Hulk: Reach, trample
// Enrage — Whenever Red Hulk is dealt damage, put a +1/+1 counter on him. When you do, he deals damage equal to the number of +1/+1 counters on him to any other target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RED_HULK,
        "Red Hulk",
        "{4}{R}{R}",
        &["Gamma", "Berserker", "Villain"],
        6,
        7,
    )
    .legendary()
    .with_keywords(&[Reach, Trample])
    .with_ability(
        // Enrage is an ability word (rule 207.2c). "When you do" (603.12):
        // only if the counter was put (not once he's left the battlefield).
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            Effect::seq(vec![
                Effect::plus_one_counters_on_self(1).named("counters"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("counters"),
                        n: 1,
                    },
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::any_other_target(ObjectFilter::attached_self())],
                        effect: Box::new(Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Target(0),
                            amount: Amount::Quantity {
                                of: Objects::This,
                                what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                            },
                        }),
                    },
                ),
            ]),
        )
        .with_text("Enrage — Whenever Red Hulk is dealt damage, put a +1/+1 counter on him. When you do, he deals damage equal to the number of +1/+1 counters on him to any other target."),
    )
}
