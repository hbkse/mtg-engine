use crate::helpers::*;
use crate::ids::STAG_BEETLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::object::*;
use mtg_engine_core::target::*;

// Stag Beetle: This creature enters with X +1/+1 counters on it, where X is the number of other creatures on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STAG_BEETLE, "Stag Beetle", "{3}{G}{G}", &["Insect"], 0, 0)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: count(ObjectFilter::creature().other()),
            condition: None,
        }))
}
