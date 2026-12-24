use crate::ids::SERVANT_OF_THE_SCALE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Servant of the Scale: This creature enters with a +1/+1 counter on it.
// When this creature dies, put X +1/+1 counters on target creature you control, where X is the number of +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SERVANT_OF_THE_SCALE, "Servant of the Scale", "{G}", &["Human", "Soldier"], 0, 0)
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::creature().you_control()],
            // Rule 608.2h: the counters it had as it died.
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Quantity { of: Objects::This, what: Quantity::Counters(CounterKind::PlusOnePlusOne) },
            },
        )
        .with_text("When this creature dies, put X +1/+1 counters on target creature you control, where X is the number of +1/+1 counters on this creature."),
    )
}
