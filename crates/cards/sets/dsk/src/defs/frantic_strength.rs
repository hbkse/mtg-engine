use crate::ids::FRANTIC_STRENGTH;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Flash, Trample},
    StaticAbility,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Frantic Strength: Flash
// Enchant creature
// Enchanted creature gets +2/+2 and has trample.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FRANTIC_STRENGTH,
        "Frantic Strength",
        "{2}{G}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Flash])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Fixed(2),
        toughness: Amount::Fixed(2),
    }))
    .with_ability(Ability::grant(ObjectFilter::attached(), Trample))
}
