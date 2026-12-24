use crate::helpers::*;
use crate::ids::HOLD_THE_GATES;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Hold the Gates: Creatures you control get +0/+1 for each Gate you control and have vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HOLD_THE_GATES, "Hold the Gates", "{2}{W}")
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: creatures_you_control(),
            power: Amount::Fixed(0),
            toughness: count(ObjectFilter::permanent().subtype("Gate").you_control()),
        }))
        .with_ability(Ability::grant(creatures_you_control(), Keyword::Vigilance))
}
