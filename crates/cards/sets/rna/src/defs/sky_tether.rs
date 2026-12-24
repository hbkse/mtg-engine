use crate::helpers::*;
use crate::ids::SKY_TETHER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Sky Tether: Enchant creature
// Enchanted creature has defender and loses flying.
pub fn card() -> CardDefinition {
    CardDefinition::aura(SKY_TETHER, "Sky Tether", "{W}", ObjectFilter::creature())
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Defender))
        .with_ability(becomes(CharacteristicChanges {
            lose_keywords: vec![Keyword::Flying],
            ..Default::default()
        }))
}
