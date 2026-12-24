use crate::helpers::*;
use crate::ids::SAMURAIS_KATANA;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Haste, Trample},
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Samurai's Katana: Job select (When this Equipment enters, create a 1/1 colorless Hero creature token, then attach this to it.)
// Equipped creature gets +2/+2, has trample and haste, and is a Samurai in addition to its other types.
// Murasame — Equip {5}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SAMURAIS_KATANA, "Samurai's Katana", "{2}{R}", "{5}")
        .with_ability(Ability::job_select())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        .with_ability(Ability::grant(ObjectFilter::attached(), Trample))
        .with_ability(Ability::grant(ObjectFilter::attached(), Haste))
        .with_ability(becomes(CharacteristicChanges {
            add_subtypes: strings(&["Samurai"]),
            ..Default::default()
        }))
}
