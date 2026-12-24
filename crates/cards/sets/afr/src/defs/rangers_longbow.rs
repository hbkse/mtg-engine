use crate::ids::RANGERS_LONGBOW;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Ranger's Longbow: Equipped creature gets +2/+1 and has reach.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(RANGERS_LONGBOW, "Ranger's Longbow", "{1}{G}", "{3}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Reach))
}
