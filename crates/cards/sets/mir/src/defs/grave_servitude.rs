use crate::helpers::*;
use crate::ids::GRAVE_SERVITUDE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Grave Servitude: You may cast this spell as though it had flash. If you cast it any time a sorcery couldn't have been cast, the controller of the permanent it becomes sacrifices it at the beginning of the next cleanup step.
// Enchant creature
// Enchanted creature gets +3/-1 and is black.
pub fn card() -> CardDefinition {
    flash_until_cleanup(CardDefinition::aura(
        GRAVE_SERVITUDE,
        "Grave Servitude",
        "{1}{B}",
        ObjectFilter::creature(),
    ))
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, -1))
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached(),
        changes: CharacteristicChanges {
            set_colors: Some(vec![Color::Black]),
            ..Default::default()
        },
    }))
}
