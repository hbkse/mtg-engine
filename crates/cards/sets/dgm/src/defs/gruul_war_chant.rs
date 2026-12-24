use crate::helpers::*;
use crate::ids::GRUUL_WAR_CHANT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Gruul War Chant: Attacking creatures you control get +1/+0 and have menace.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GRUUL_WAR_CHANT, "Gruul War Chant", "{2}{R}{G}")
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: creatures_you_control().attacking(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        }))
        .with_ability(Ability::grant(
            creatures_you_control().attacking(),
            Keyword::Menace,
        ))
}
