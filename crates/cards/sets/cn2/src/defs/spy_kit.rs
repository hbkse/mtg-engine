use crate::ids::SPY_KIT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Spy Kit: Equipped creature gets +1/+1 and has all names of nonlegendary creature cards in addition to its name.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SPY_KIT, "Spy Kit", "{2}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached(),
            changes: CharacteristicChanges {
                all_nonlegendary_creature_names: true,
                ..Default::default()
            },
        }))
}
