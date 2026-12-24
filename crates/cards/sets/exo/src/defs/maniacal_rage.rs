use crate::ids::MANIACAL_RAGE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Maniacal Rage: Enchant creature
// Enchanted creature gets +2/+2 and can't block.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MANIACAL_RAGE,
        "Maniacal Rage",
        "{1}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantBlock,
    }))
}
