use crate::ids::ARMAMENT_CORPS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Armament Corps: When this creature enters, distribute two +1/+1 counters among one or two target creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARMAMENT_CORPS,
        "Armament Corps",
        "{2}{W}{B}{G}",
        &["Human", "Soldier"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::creature().you_control().divided_among_at_most(2, 2)],
            Effect::PutCounters {
                on: Objects::EachTarget,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Listings,
            },
        )
        .with_text("When this creature enters, distribute two +1/+1 counters among one or two target creatures you control."),
    )
}
