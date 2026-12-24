use crate::ids::BARK_OF_DORAN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Bark of Doran: Equipped creature gets +0/+1.
// As long as equipped creature's toughness is greater than its power, it assigns combat damage equal to its toughness rather than its power.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(BARK_OF_DORAN, "Bark of Doran", "{1}{W}", "{1}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 1))
        .with_ability(Ability::Static(
            StaticAbility::AssignCombatDamageByToughness {
                filter: ObjectFilter::attached().toughness_above_power(),
            },
        ))
}
