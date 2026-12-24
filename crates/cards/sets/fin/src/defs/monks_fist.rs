use crate::helpers::*;
use crate::ids::MONKS_FIST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Monk's Fist: Job select (When this Equipment enters, create a 1/1 colorless Hero creature token, then attach this to it.)
// Equipped creature gets +1/+0 and is a Monk in addition to its other types.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(MONKS_FIST, "Monk's Fist", "{2}", "{2}")
        .with_ability(Ability::job_select())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(becomes(CharacteristicChanges {
            add_subtypes: strings(&["Monk"]),
            ..Default::default()
        }))
}
