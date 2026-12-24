use crate::helpers::*;
use crate::ids::ELDER_CATHAR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Elder Cathar: When this creature dies, put a +1/+1 counter on target creature you control. If that creature is a Human, put two +1/+1 counters on it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ELDER_CATHAR, "Elder Cathar", "{2}{W}", &["Human", "Soldier"], 2, 2)
        .with_ability(Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::IfElse {
                    condition: Box::new(Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::creature().subtype("Human"),
                    }),
                    then: Box::new(Amount::Fixed(2)),
                    otherwise: Box::new(Amount::Fixed(1)),
                },
            },
        )
        .with_text("When this creature dies, put a +1/+1 counter on target creature you control. If that creature is a Human, put two +1/+1 counters on it instead."))
}
