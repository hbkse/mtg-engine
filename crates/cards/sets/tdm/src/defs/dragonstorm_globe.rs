use crate::helpers::*;
use crate::ids::DRAGONSTORM_GLOBE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Dragonstorm Globe: Each Dragon you control enters with an additional +1/+1 counter on it.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DRAGONSTORM_GLOBE, "Dragonstorm Globe", "{3}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::permanent().subtype("Dragon").you_control(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            condition: None,
        }))
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
}
