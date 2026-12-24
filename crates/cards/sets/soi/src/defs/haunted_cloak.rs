use crate::ids::HAUNTED_CLOAK;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Haunted Cloak: Equipped creature has vigilance, trample, and haste.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(HAUNTED_CLOAK, "Haunted Cloak", "{3}", "{1}")
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Vigilance))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Haste))
}
