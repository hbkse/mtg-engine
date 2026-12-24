use crate::ids::DRALNUS_CRUSADE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Dralnu's Crusade: All Goblins get +1/+1.
// All Goblins are black and are Zombies in addition to their other creature types.
pub fn card() -> CardDefinition {
    let goblins = || ObjectFilter::permanent().subtype("Goblin");
    CardDefinition::enchantment(DRALNUS_CRUSADE, "Dralnu's Crusade", "{1}{B}{R}")
        .with_ability(Ability::anthem(goblins(), 1, 1))
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: goblins(),
            changes: CharacteristicChanges {
                set_colors: Some(vec![Color::Black]),
                add_subtypes: vec!["Zombie".to_string()],
                ..Default::default()
            },
        }))
}
