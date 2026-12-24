use crate::helpers::*;
use crate::ids::BARDS_BOW;
use mtg_engine_core::ability::{Ability, Keyword::Reach};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Bard's Bow: Job select (When this Equipment enters, create a 1/1 colorless Hero creature token, then attach this to it.)
// Equipped creature gets +2/+2, has reach, and is a Bard in addition to its other types.
// Perseus's Bow — Equip {6} ({6}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(BARDS_BOW, "Bard's Bow", "{2}{G}", "{6}")
        .with_ability(Ability::job_select())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        .with_ability(Ability::grant(ObjectFilter::attached(), Reach))
        .with_ability(becomes(CharacteristicChanges {
            add_subtypes: strings(&["Bard"]),
            ..Default::default()
        }))
}
