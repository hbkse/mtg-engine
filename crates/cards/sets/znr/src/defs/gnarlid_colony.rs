use crate::helpers::*;
use crate::ids::GNARLID_COLONY;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Gnarlid Colony: Kicker {2}{G}. If this creature was kicked, it enters with two +1/+1 counters on it. Each creature you control with a +1/+1 counter on it has trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GNARLID_COLONY, "Gnarlid Colony", "{1}{G}", &["Beast"], 2, 2)
        .with_ability(Ability::kicker("{2}{G}"))
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(2),
            condition: Some(Condition::Kicked),
        }))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
            ability: Box::new(Ability::Keyword(Trample)),
        }))
}
