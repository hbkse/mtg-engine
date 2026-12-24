use crate::helpers::*;
use crate::ids::ULTROS_OBNOXIOUS_OCTOPUS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Ultros, Obnoxious Octopus: Whenever you cast a noncreature spell, if at least four mana was spent to cast it, tap target creature an opponent controls and put a stun counter on it.
// Whenever you cast a noncreature spell, if at least eight mana was spent to cast it, put eight +1/+1 counters on Ultros.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ULTROS_OBNOXIOUS_OCTOPUS,
        "Ultros, Obnoxious Octopus",
        "{1}{U}",
        &["Octopus"],
        2,
        1,
    )
    .legendary()
    .with_ability(
        Ability::triggered_if(
            Trigger::casts(Who::You, noncreature_spell()),
            Condition::AmountAtLeast {
                amount: mana_spent_on(Objects::Triggering),
                n: 4,
            },
            vec![TargetSpec::object(opponents_creature())],
            tap_and_stun(Objects::Target(0)),
        )
        .with_text("Whenever you cast a noncreature spell, if at least four mana was spent to cast it, tap target creature an opponent controls and put a stun counter on it."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::casts(Who::You, noncreature_spell()),
            Condition::AmountAtLeast {
                amount: mana_spent_on(Objects::Triggering),
                n: 8,
            },
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(8),
            },
        )
        .with_text("Whenever you cast a noncreature spell, if at least eight mana was spent to cast it, put eight +1/+1 counters on Ultros."),
    )
}
