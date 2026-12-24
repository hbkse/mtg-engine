use crate::ids::LIVING_PLANE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Living Plane: All lands are 1/1 creatures that are still lands.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LIVING_PLANE, "Living Plane", "{2}{G}{G}")
        .with_supertype(mtg_engine_core::card::Supertype::World)
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent().with_type(CardType::Land),
            changes: CharacteristicChanges {
                add_types: vec![CardType::Creature],
                set_base_pt: Some((1, 1)),
                ..Default::default()
            },
        }))
}
