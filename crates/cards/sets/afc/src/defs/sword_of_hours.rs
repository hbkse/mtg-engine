use crate::helpers::*;
use crate::ids::SWORD_OF_HOURS;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Sword of Hours: Whenever equipped creature attacks, put a +1/+1 counter on it.
// Whenever equipped creature deals combat damage, roll a d12. If the result is greater than the damage dealt or the result is 12, double the number of +1/+1 counters on that creature.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    // Rule 706.4.
    let greater_or_12 = Condition::Any(vec![
        Condition::AmountAtLeast {
            amount: Amount::Minus(
                Box::new(Amount::named("result")),
                Box::new(Amount::EventAmount),
            ),
            n: 1,
        },
        Condition::AmountEquals {
            amount: Amount::named("result"),
            n: 12,
        },
    ]);
    CardDefinition::equipment(SWORD_OF_HOURS, "Sword of Hours", "{2}", "{2}")
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached()),
                vec![],
                plus_one_counter(Objects::Triggering),
            )
            .with_text("Whenever equipped creature attacks, put a +1/+1 counter on it."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached(),
                    Some(true),
                    DamageRecipient::Anything,
                ),
                vec![],
                Effect::seq(vec![
                    Effect::roll_die(12, vec![]).named("result"),
                    Effect::when(
                        greater_or_12,
                        Effect::DoubleCounters {
                            on: Objects::Triggering,
                            counter: Some(CounterKind::PlusOnePlusOne),
                        },
                    ),
                ]),
            )
            .with_text("Whenever equipped creature deals combat damage, roll a d12. If the result is greater than the damage dealt or the result is 12, double the number of +1/+1 counters on that creature."),
        )
}
