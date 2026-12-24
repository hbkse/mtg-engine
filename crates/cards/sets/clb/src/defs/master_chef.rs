use crate::helpers::*;
use crate::ids::MASTER_CHEF;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Master Chef: Commander creatures you own have "This creature enters with an additional +1/+1 counter on it" and "Other creatures you control enter with an additional +1/+1 counter on them."
pub fn card() -> CardDefinition {
    let additional_counter = |filter: ObjectFilter| {
        commander_creatures_have(Ability::Static(StaticAbility::EntersWithCounters {
            filter,
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            condition: None,
        }))
    };
    background(MASTER_CHEF, "Master Chef", "{2}{G}")
        .with_ability(additional_counter(ObjectFilter::attached_self()))
        .with_ability(additional_counter(creatures_you_control().other()))
}
