use crate::ids::ON_SERRAS_WINGS;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// On Serra's Wings: Enchant creature
// Enchanted creature is legendary, gets +1/+1, and has flying, vigilance, and lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ON_SERRAS_WINGS,
        "On Serra's Wings",
        "{3}{W}",
        ObjectFilter::creature(),
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached(),
        changes: CharacteristicChanges {
            add_supertypes: vec![Supertype::Legendary],
            ..Default::default()
        },
    }))
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
    .with_ability(Ability::grant(ObjectFilter::attached(), Vigilance))
    .with_ability(Ability::grant(ObjectFilter::attached(), Lifelink))
}
