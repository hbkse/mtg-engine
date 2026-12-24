use crate::helpers::*;
use crate::ids::FORGOTTEN_ANCIENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::*;
use mtg_engine_core::target::*;

// Forgotten Ancient: Whenever a player casts a spell, you may put a +1/+1 counter on this creature.
// At the beginning of your upkeep, you may move any number of +1/+1 counters from this creature onto other creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FORGOTTEN_ANCIENT,
        "Forgotten Ancient",
        "{3}{G}",
        &["Elemental"],
        0,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell()),
            vec![],
            may(Effect::plus_one_counters_on_self(1)),
        )
        .with_text("Whenever a player casts a spell, you may put a +1/+1 counter on this creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::when(
                // Rule 122.5: nothing moves if this has left the battlefield.
                Condition::All(vec![
                    one_exists(ObjectFilter::attached_self()),
                    one_exists(ObjectFilter::creature().other()),
                ]),
                Effect::seq(vec![
                    // Rule 122.5: moved counters are removed from here and put there.
                    Effect::ChooseNumber {
                        min: 0,
                        max: Some(counters_on_this(CounterKind::PlusOnePlusOne)),
                    },
                    Effect::RemoveCounters {
                        from: Objects::This,
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::ChosenNumber,
                    },
                    Effect::DistributeCounters {
                        among: ObjectFilter::creature().other(),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::ChosenNumber,
                    },
                ]),
            ),
        )
        .with_text("At the beginning of your upkeep, you may move any number of +1/+1 counters from this creature onto other creatures."),
    )
}
