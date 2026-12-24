use crate::helpers::*;
use crate::ids::CONFORMER_SHURIKEN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Conformer Shuriken: Equipped creature has "Whenever this creature attacks, tap target creature defending player controls. If that creature has greater power than this creature, put a number of +1/+1 counters on this creature equal to the difference."
// Equip {2}
pub fn card() -> CardDefinition {
    let power = |of| {
        Box::new(Amount::Quantity {
            of,
            what: Quantity::Power,
        })
    };
    let difference = || Amount::Minus(power(Objects::Target(0)), power(Objects::This));
    CardDefinition::equipment(CONFORMER_SHURIKEN, "Conformer Shuriken", "{2}", "{2}")
        .legendary()
        .with_ability(have(
            ObjectFilter::attached(),
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(
                    ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
                )],
                Effect::seq(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: difference(),
                            n: 1,
                        },
                        Effect::PutCounters {
                            on: Objects::This,
                            counter: CounterKind::PlusOnePlusOne,
                            count: difference(),
                        },
                    ),
                ]),
            )
            .with_text("Whenever this creature attacks, tap target creature defending player controls. If that creature has greater power than this creature, put a number of +1/+1 counters on this creature equal to the difference."),
        ))
}
