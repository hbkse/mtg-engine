use crate::ids::VIBRANIUM_ENERGY_DAGGERS;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Vibranium Energy Daggers: Indestructible (Effects that say "destroy" don't destroy this Equipment.)
// Equipped creature gets +2/+2.
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(
        VIBRANIUM_ENERGY_DAGGERS,
        "Vibranium Energy Daggers",
        "{1}",
        "{3}",
    )
    .with_keywords(&[Indestructible])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
}
