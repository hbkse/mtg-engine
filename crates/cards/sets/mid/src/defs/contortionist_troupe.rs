use crate::helpers::*;
use crate::ids::CONTORTIONIST_TROUPE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Contortionist Troupe: This creature enters with X +1/+1 counters on it.
// Coven — At the beginning of your end step, if you control three or more creatures with different powers, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    let coven = || Condition::AmountAtLeast {
        amount: Amount::Aggregate {
            over: Objects::Matching(creatures_you_control()),
            what: Aggregate::DistinctPowers,
        },
        n: 3,
    };
    CardDefinition::creature(CONTORTIONIST_TROUPE, "Contortionist Troupe", "{X}{G}", &["Human"], 0, 0)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::X,
            condition: None,
        }))
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                coven(),
                vec![TargetSpec::creature().you_control()],
                plus_one_counter_on(Objects::Target(0)),
            )
            .with_text("Coven — At the beginning of your end step, if you control three or more creatures with different powers, put a +1/+1 counter on target creature you control."),
        )
}
