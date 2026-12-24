use crate::ids::KORMUS_BELL;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Kormus Bell: All Swamps are 1/1 black creatures that are still lands.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(KORMUS_BELL, "Kormus Bell", "{4}").with_ability(Ability::Static(
        StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Land)
                .subtype("Swamp"),
            changes: CharacteristicChanges {
                add_types: vec![CardType::Creature],
                set_colors: Some(vec![Color::Black]),
                set_base_pt: Some((1, 1)),
                ..Default::default()
            },
        },
    ))
}
