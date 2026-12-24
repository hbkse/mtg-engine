use crate::ids::DRACOGENESIS;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Dracogenesis: You may cast Dragon spells without paying their mana costs.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DRACOGENESIS, "Dracogenesis", "{6}{R}{R}").with_ability(
        Ability::Static(StaticAbility::cast_without_paying_mana_cost(
            ObjectFilter::spell().subtype("Dragon"),
            Who::You,
        )),
    )
}
