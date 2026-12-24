use crate::ids::ALMOST_PERFECT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Almost Perfect: Enchant creature
// Enchanted creature has base power and toughness 9/10 and has indestructible.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ALMOST_PERFECT,
        "Almost Perfect",
        "{4}{G}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached(),
        changes: CharacteristicChanges {
            set_base_pt: Some((9, 10)),
            add_abilities: vec![Ability::Keyword(Keyword::Indestructible)],
            ..Default::default()
        },
    }))
}
