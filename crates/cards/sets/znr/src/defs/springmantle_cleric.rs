use crate::helpers::*;
use crate::ids::SPRINGMANTLE_CLERIC;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Springmantle Cleric: This creature enters with a +1/+1 counter on it for each color of mana spent to cast it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPRINGMANTLE_CLERIC,
        "Springmantle Cleric",
        "{4}{G}",
        &["Elf", "Cleric"],
        2,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: colors_spent(),
        condition: None,
    }))
}
