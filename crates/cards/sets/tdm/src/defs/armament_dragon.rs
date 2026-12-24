use crate::ids::ARMAMENT_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Armament Dragon: Flying
// When this creature enters, distribute three +1/+1 counters among one, two, or three target creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARMAMENT_DRAGON, "Armament Dragon", "{3}{W}{B}{G}", &["Dragon"], 3, 4)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                mtg_engine_core::ability::Trigger::this_enters(),
                vec![TargetSpec::creature().you_control().divided_among_at_most(3, 3)],
                Effect::PutCounters {
                    on: Objects::EachTarget,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Listings,
                },
            )
            .with_text("When this creature enters, distribute three +1/+1 counters among one, two, or three target creatures you control."),
        )
}
