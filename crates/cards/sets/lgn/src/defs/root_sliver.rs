use crate::ids::ROOT_SLIVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Root Sliver: This spell can't be countered.
// Sliver spells can't be countered.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROOT_SLIVER, "Root Sliver", "{3}{G}", &["Sliver"], 2, 2)
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().subtype("Sliver"),
        )))
}
