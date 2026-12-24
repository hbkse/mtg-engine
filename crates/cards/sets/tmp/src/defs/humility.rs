use crate::ids::HUMILITY;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Humility: All creatures lose all abilities and have base power and toughness 1/1.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HUMILITY, "Humility", "{2}{W}{W}")
        // Rules 613.1f and 613.4b.
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::creature(),
            changes: CharacteristicChanges {
                lose_all_abilities: true,
                set_base_pt: Some((1, 1)),
                ..Default::default()
            },
        }))
}
