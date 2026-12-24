use crate::ids::STONE_CALENDAR;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Stone Calendar: Spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(STONE_CALENDAR, "Stone Calendar", "{5}").with_ability(Ability::Static(
        StaticAbility::cost_reduction_mana(ObjectFilter::spell(), "{1}"),
    ))
}
