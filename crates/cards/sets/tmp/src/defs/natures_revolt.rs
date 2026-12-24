use crate::ids::NATURES_REVOLT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Nature's Revolt: All lands are 2/2 creatures that are still lands.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(NATURES_REVOLT, "Nature's Revolt", "{3}{G}{G}").with_ability(
        Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent().with_type(CardType::Land),
            changes: CharacteristicChanges {
                add_types: vec![CardType::Creature],
                set_base_pt: Some((2, 2)),
                ..Default::default()
            },
        }),
    )
}
