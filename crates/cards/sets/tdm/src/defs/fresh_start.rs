use crate::helpers::*;
use crate::ids::FRESH_START;
use mtg_engine_core::ability::{Ability, Keyword::Flash};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Fresh Start: Flash
// Enchant creature
// Enchanted creature gets -5/-0 and loses all abilities.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FRESH_START,
        "Fresh Start",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Flash])
    .with_ability(Ability::anthem(ObjectFilter::attached(), -5, 0))
    .with_ability(becomes(CharacteristicChanges {
        lose_all_abilities: true,
        ..Default::default()
    }))
}
