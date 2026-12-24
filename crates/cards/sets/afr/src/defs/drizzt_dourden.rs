use crate::helpers::*;
use crate::ids::DRIZZT_DOURDEN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Drizzt Do'Urden: Double strike
// When Drizzt enters, create Guenhwyvar, a legendary 4/1 green Cat creature token with trample.
// Whenever a creature dies, if it had power greater than Drizzt's power, put a number of +1/+1 counters on Drizzt equal to the difference.
pub fn card() -> CardDefinition {
    // The dying creature is judged as it last existed.
    let theirs = || Amount::Quantity {
        of: Objects::Triggering,
        what: Quantity::Power,
    };
    let mine = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Power,
    };
    CardDefinition::creature(
        DRIZZT_DOURDEN,
        "Drizzt Do'Urden",
        "{3}{G}{W}",
        &["Elf", "Ranger"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("afr", token_ids::GUENHWYVAR), 1))
            .with_text("When Drizzt enters, create Guenhwyvar, a legendary 4/1 green Cat creature token with trample."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::dies(ObjectFilter::creature()),
            Condition::AmountAtLeast {
                amount: Amount::Minus(Box::new(theirs()), Box::new(mine())),
                n: 1,
            },
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Minus(Box::new(theirs()), Box::new(mine())),
            },
        )
        .with_text("Whenever a creature dies, if it had power greater than Drizzt's power, put a number of +1/+1 counters on Drizzt equal to the difference."),
    )
}
