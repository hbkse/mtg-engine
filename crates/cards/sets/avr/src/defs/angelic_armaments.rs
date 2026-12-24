use crate::helpers::*;
use crate::ids::ANGELIC_ARMAMENTS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Angelic Armaments: Equipped creature gets +2/+2, has flying, and is a white Angel in addition to its other colors and types.
// Equip {4} ({4}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(ANGELIC_ARMAMENTS, "Angelic Armaments", "{3}", "{4}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
        .with_ability(becomes(CharacteristicChanges {
            add_colors: vec![Color::White],
            add_subtypes: vec!["Angel".to_string()],
            ..Default::default()
        }))
}
