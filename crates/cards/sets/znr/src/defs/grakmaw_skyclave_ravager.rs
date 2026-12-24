use crate::helpers::*;
use crate::ids::GRAKMAW_SKYCLAVE_RAVAGER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Grakmaw, Skyclave Ravager: Grakmaw enters with three +1/+1 counters on it.
// Whenever another creature you control dies, if it had a +1/+1 counter on it, put a +1/+1 counter on Grakmaw.
// When Grakmaw dies, create an X/X black and green Hydra creature token, where X is the number of +1/+1 counters on Grakmaw.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAKMAW_SKYCLAVE_RAVAGER,
        "Grakmaw, Skyclave Ravager",
        "{1}{B}{G}",
        &["Hydra", "Horror"],
        0,
        0,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(3),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::dies(
                creatures_you_control()
                    .other()
                    .with_counter(CounterKind::PlusOnePlusOne),
            ),
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text("Whenever another creature you control dies, if it had a +1/+1 counter on it, put a +1/+1 counter on Grakmaw."),
    )
    .with_ability(
        Ability::when_dies(Effect::sized_tokens(
            token("znr", token_ids::HYDRA_X_X_BLACK_GREEN),
            Amount::Fixed(1),
            Amount::Quantity {
                of: Objects::This,
                what: Quantity::Counters(CounterKind::PlusOnePlusOne),
            },
        ))
        .with_text("When Grakmaw dies, create an X/X black and green Hydra creature token, where X is the number of +1/+1 counters on Grakmaw."),
    )
}
