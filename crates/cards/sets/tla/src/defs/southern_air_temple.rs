use crate::helpers::{another_shrine_enters, creatures_you_control, shrines_you_control};
use crate::ids::SOUTHERN_AIR_TEMPLE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Southern Air Temple: When Southern Air Temple enters, put X +1/+1 counters on each creature you control, where X is the number of Shrines you control.
// Whenever another Shrine you control enters, put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    let counters_on_each = |count: Amount| Effect::PutCounters {
        on: Objects::Matching(creatures_you_control()),
        counter: CounterKind::PlusOnePlusOne,
        count,
    };
    CardDefinition::enchantment(SOUTHERN_AIR_TEMPLE, "Southern Air Temple", "{3}{W}")
        .legendary()
        .with_subtypes(&["Shrine"])
        .with_ability(
            Ability::when_enters(counters_on_each(shrines_you_control()))
                .with_text("When Southern Air Temple enters, put X +1/+1 counters on each creature you control, where X is the number of Shrines you control."),
        )
        .with_ability(
            Ability::triggered(
                another_shrine_enters(),
                vec![],
                counters_on_each(Amount::Fixed(1)),
            )
            .with_text("Whenever another Shrine you control enters, put a +1/+1 counter on each creature you control."),
        )
}
