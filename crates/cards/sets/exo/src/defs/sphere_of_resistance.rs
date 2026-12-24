use crate::ids::SPHERE_OF_RESISTANCE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Sphere of Resistance: Spells cost {1} more to cast.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SPHERE_OF_RESISTANCE, "Sphere of Resistance", "{2}").with_ability(
        Ability::Static(StaticAbility::CostIncrease {
            spells: ObjectFilter::spell(),
            amount: 1,
        }),
    )
}
