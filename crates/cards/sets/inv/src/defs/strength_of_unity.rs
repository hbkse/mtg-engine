use crate::helpers::*;
use crate::ids::STRENGTH_OF_UNITY;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Strength of Unity: Enchant creature
// Domain — Enchanted creature gets +1/+1 for each basic land type among lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        STRENGTH_OF_UNITY,
        "Strength of Unity",
        "{3}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: domain(),
        toughness: domain(),
    }))
}
