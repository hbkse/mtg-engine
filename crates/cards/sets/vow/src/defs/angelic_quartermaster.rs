use crate::ids::ANGELIC_QUARTERMASTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Angelic Quartermaster: Flying
// When this creature enters, put a +1/+1 counter on each of up to two other target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANGELIC_QUARTERMASTER, "Angelic Quartermaster", "{3}{W}{W}", &["Angel", "Soldier"], 3, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::creature().other()).up_to(Amount::Fixed(2))],
                Effect::PutCounters {
                    on: Objects::EachTarget,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("When this creature enters, put a +1/+1 counter on each of up to two other target creatures."),
        )
}
