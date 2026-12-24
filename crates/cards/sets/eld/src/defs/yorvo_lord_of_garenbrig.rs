use crate::helpers::*;
use crate::ids::YORVO_LORD_OF_GARENBRIG;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Yorvo, Lord of Garenbrig: Yorvo enters with four +1/+1 counters on it.
// Whenever another green creature you control enters, put a +1/+1 counter on Yorvo. Then if that creature's power is greater than Yorvo's power, put another +1/+1 counter on Yorvo.
pub fn card() -> CardDefinition {
    let power = |of: Objects| Amount::Quantity {
        of,
        what: Quantity::Power,
    };
    let counter = || Effect::PutCounters {
        on: Objects::This,
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
    };
    CardDefinition::creature(
        YORVO_LORD_OF_GARENBRIG,
        "Yorvo, Lord of Garenbrig",
        "{G}{G}{G}",
        &["Giant", "Noble"],
        0,
        0,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(4),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().color(Color::Green).other()),
            vec![],
            Effect::seq(vec![
                counter(),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Minus(
                            Box::new(power(Objects::Triggering)),
                            Box::new(power(Objects::This)),
                        ),
                        n: 1,
                    },
                    counter(),
                ),
            ]),
        )
        .with_text("Whenever another green creature you control enters, put a +1/+1 counter on Yorvo. Then if that creature's power is greater than Yorvo's power, put another +1/+1 counter on Yorvo."),
    )
}
