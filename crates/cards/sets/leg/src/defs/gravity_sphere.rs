use crate::ids::GRAVITY_SPHERE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Gravity Sphere: All creatures lose flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GRAVITY_SPHERE, "Gravity Sphere", "{2}{R}")
        .with_supertype(mtg_engine_core::card::Supertype::World)
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::creature(),
            changes: CharacteristicChanges {
                lose_keywords: vec![Keyword::Flying],
                ..Default::default()
            },
        }))
}
