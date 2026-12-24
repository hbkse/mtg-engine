use crate::helpers::*;
use crate::ids::GROUNDED;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Grounded: Enchant creature
// Enchanted creature loses flying.
pub fn card() -> CardDefinition {
    CardDefinition::aura(GROUNDED, "Grounded", "{1}{G}", ObjectFilter::creature()).with_ability(
        becomes(CharacteristicChanges {
            lose_keywords: vec![Keyword::Flying],
            ..Default::default()
        }),
    )
}
