use crate::ids::LIVING_LANDS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Living Lands: All Forests are 1/1 creatures that are still lands.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LIVING_LANDS, "Living Lands", "{3}{G}").with_ability(
        Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Land)
                .subtype("Forest"),
            changes: CharacteristicChanges {
                add_types: vec![CardType::Creature],
                set_base_pt: Some((1, 1)),
                ..Default::default()
            },
        }),
    )
}
