use crate::ids::ENCHANTED_EVENING;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Enchanted Evening: All permanents are enchantments in addition to their other types.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ENCHANTED_EVENING, "Enchanted Evening", "{3}{W/U}{W/U}")
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent(),
            changes: CharacteristicChanges {
                add_types: vec![CardType::Enchantment],
                ..Default::default()
            },
        }))
}
