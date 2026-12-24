use crate::ids::VERDUROUS_GEARHULK;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Verdurous Gearhulk: Trample
// When this creature enters, distribute four +1/+1 counters among any number of target creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VERDUROUS_GEARHULK,
        "Verdurous Gearhulk",
        "{3}{G}{G}",
        &["Construct"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            // Rule 601.2d: the division is chosen with the targets.
            vec![TargetSpec::object(ObjectFilter::creature().you_control()).divided(4)],
            Effect::PutCounters {
                on: Objects::EachTarget,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Listings,
            },
        )
        .with_text("When this creature enters, distribute four +1/+1 counters among any number of target creatures you control."),
    )
}
