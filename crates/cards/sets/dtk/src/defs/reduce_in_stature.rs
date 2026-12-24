use crate::helpers::*;
use crate::ids::REDUCE_IN_STATURE;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Reduce in Stature: Enchant creature
// Enchanted creature has base power and toughness 0/2.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        REDUCE_IN_STATURE,
        "Reduce in Stature",
        "{2}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(becomes(CharacteristicChanges {
        set_base_pt: Some((0, 2)),
        ..Default::default()
    }))
}
