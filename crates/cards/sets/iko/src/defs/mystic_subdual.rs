use crate::ids::MYSTIC_SUBDUAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mystic Subdual: Flash
// Enchant creature
// Enchanted creature gets -2/-0 and loses all abilities.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MYSTIC_SUBDUAL,
        "Mystic Subdual",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Fixed(-2),
        toughness: Amount::Fixed(0),
    }))
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached(),
        changes: CharacteristicChanges {
            lose_all_abilities: true,
            ..Default::default()
        },
    }))
}
