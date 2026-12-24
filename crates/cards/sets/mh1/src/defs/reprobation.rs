use crate::helpers::*;
use crate::ids::REPROBATION;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Reprobation: Enchant creature
// Enchanted creature loses all abilities and is a Coward creature with base power and toughness 0/1. (It keeps all supertypes but loses all other types and creature types.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        REPROBATION,
        "Reprobation",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    // Rules 205.1a-b: only its supertypes stay.
    .with_ability(becomes(CharacteristicChanges {
        set_types: Some(vec![CardType::Creature]),
        set_subtypes: Some(strings(&["Coward"])),
        lose_all_abilities: true,
        set_base_pt: Some((0, 1)),
        ..Default::default()
    }))
}
