use crate::ids::LUMINOUS_BONDS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Luminous Bonds: Enchant creature
// Enchanted creature can't attack or block.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        LUMINOUS_BONDS,
        "Luminous Bonds",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttackOrBlock,
    }))
}
