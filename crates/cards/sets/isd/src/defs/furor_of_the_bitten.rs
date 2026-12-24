use crate::ids::FUROR_OF_THE_BITTEN;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Furor of the Bitten: Enchant creature
// Enchanted creature gets +2/+2 and attacks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FUROR_OF_THE_BITTEN,
        "Furor of the Bitten",
        "{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    // Rule 508.1d: a requirement on attacking.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
}
