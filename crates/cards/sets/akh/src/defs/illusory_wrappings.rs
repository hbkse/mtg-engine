use crate::helpers::*;
use crate::ids::ILLUSORY_WRAPPINGS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Illusory Wrappings: Enchant creature
// Enchanted creature has base power and toughness 0/2.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ILLUSORY_WRAPPINGS,
        "Illusory Wrappings",
        "{2}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(becomes(CharacteristicChanges {
        set_base_pt: Some((0, 2)),
        ..Default::default()
    }))
}
