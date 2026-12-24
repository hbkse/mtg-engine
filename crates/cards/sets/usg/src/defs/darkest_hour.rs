use crate::ids::DARKEST_HOUR;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Darkest Hour: All creatures are black.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DARKEST_HOUR, "Darkest Hour", "{B}").with_ability(
        // Rule 613.1e: a color-changing effect in layer 5.
        Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::creature(),
            changes: CharacteristicChanges {
                set_colors: Some(vec![Color::Black]),
                ..Default::default()
            },
        }),
    )
}
