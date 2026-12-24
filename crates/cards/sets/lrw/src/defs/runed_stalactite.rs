use crate::ids::RUNED_STALACTITE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::*;

// Runed Stalactite: Equipped creature gets +1/+1 and is every creature type.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(RUNED_STALACTITE, "Runed Stalactite", "{1}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached(),
            changes: CharacteristicChanges {
                all_creature_types: true,
                ..Default::default()
            },
        }))
}
