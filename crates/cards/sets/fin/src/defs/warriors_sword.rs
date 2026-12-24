use crate::helpers::*;
use crate::ids::WARRIORS_SWORD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Warrior's Sword: Job select (When this Equipment enters, create a 1/1 colorless Hero creature token, then attach this to it.)
// Equipped creature gets +3/+2 and is a Warrior in addition to its other types.
// Equip {5} ({5}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(WARRIORS_SWORD, "Warrior's Sword", "{3}{R}", "{5}")
        .with_ability(Ability::job_select())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 2))
        .with_ability(becomes(CharacteristicChanges {
            add_subtypes: strings(&["Warrior"]),
            ..Default::default()
        }))
}
