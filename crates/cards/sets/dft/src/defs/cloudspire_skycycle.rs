use crate::helpers::*;
use crate::ids::CLOUDSPIRE_SKYCYCLE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Cloudspire Skycycle: Flying
// When this Vehicle enters, distribute two +1/+1 counters among one or two other target Vehicles and/or creatures you control.
// Crew 1
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CLOUDSPIRE_SKYCYCLE, "Cloudspire Skycycle", "{2}{R}{W}")
        .with_subtypes(&["Vehicle"])
        .with_pt(2, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(creature_or_vehicle().you_control().other())
                    .divided_among_at_most(2, 2)],
                Effect::PutCounters {
                    on: Objects::EachTarget,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Listings,
                },
            )
            .with_text("When this Vehicle enters, distribute two +1/+1 counters among one or two other target Vehicles and/or creatures you control."),
        )
        .with_ability(Ability::crew(1))
}
