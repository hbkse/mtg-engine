use crate::helpers::*;
use crate::ids::VASTWOOD_HYDRA;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Vastwood Hydra: This creature enters with X +1/+1 counters on it.
// When this creature dies, you may distribute a number of +1/+1 counters equal to the number of +1/+1 counters on this creature among any number of creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VASTWOOD_HYDRA,
        "Vastwood Hydra",
        "{X}{G}{G}",
        &["Hydra"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::X,
        condition: None,
    }))
    .with_ability(
        // Rule 603.10a: the counters it had as it last existed on the
        // battlefield; 608.2d: the division is chosen as it resolves.
        Ability::when_dies(Effect::Optional {
            effect: Box::new(Effect::DistributeCounters {
                among: creatures_you_control(),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                },
            }),
        })
        .with_text("When this creature dies, you may distribute a number of +1/+1 counters equal to the number of +1/+1 counters on this creature among any number of creatures you control."),
    )
}
