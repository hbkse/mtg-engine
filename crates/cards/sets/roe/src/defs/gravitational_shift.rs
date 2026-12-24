use crate::ids::GRAVITATIONAL_SHIFT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Gravitational Shift: Creatures with flying get +2/+0.
// Creatures without flying get -2/-0.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GRAVITATIONAL_SHIFT, "Gravitational Shift", "{3}{U}{U}")
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::creature().with_keyword(Keyword::Flying),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        }))
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::creature().without_keyword(Keyword::Flying),
            power: Amount::Fixed(-2),
            toughness: Amount::Fixed(0),
        }))
}
