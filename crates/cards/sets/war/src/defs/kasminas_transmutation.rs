use crate::helpers::*;
use crate::ids::KASMINAS_TRANSMUTATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Kasmina's Transmutation: Enchant creature
// Enchanted creature loses all abilities and has base power and toughness 1/1.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        KASMINAS_TRANSMUTATION,
        "Kasmina's Transmutation",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(becomes(CharacteristicChanges {
        lose_all_abilities: true,
        set_base_pt: Some((1, 1)),
        ..Default::default()
    }))
}
