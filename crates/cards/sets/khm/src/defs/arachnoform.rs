use crate::ids::ARACHNOFORM;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Arachnoform: Enchant creature
// Enchanted creature gets +2/+2, has reach, and is every creature type.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ARACHNOFORM,
        "Arachnoform",
        "{1}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Reach))
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached(),
        changes: CharacteristicChanges {
            all_creature_types: true,
            ..Default::default()
        },
    }))
}
