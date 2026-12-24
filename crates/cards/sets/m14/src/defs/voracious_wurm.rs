use crate::ids::VORACIOUS_WURM;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Voracious Wurm: This creature enters with X +1/+1 counters on it, where X is the amount of life you've gained this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VORACIOUS_WURM, "Voracious Wurm", "{1}{G}", &["Wurm"], 2, 2)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::life_gained_this_turn(),
            condition: None,
        }))
}
