use crate::ids::SHORT_BOW;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Short Bow: Equipped creature gets +1/+1 and has reach and vigilance.
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SHORT_BOW, "Short Bow", "{2}", "{1}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::grant(ObjectFilter::attached(), Reach))
        .with_ability(Ability::grant(ObjectFilter::attached(), Vigilance))
}
