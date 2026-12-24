use crate::helpers::*;
use crate::ids::GLORY_OF_WARFARE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Glory of Warfare: During your turn, creatures you control get +2/+0.
// During turns other than yours, creatures you control get +0/+2.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GLORY_OF_WARFARE, "Glory of Warfare", "{2}{R}{W}")
        .with_ability(Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::ModifyPowerToughness {
                filter: creatures_you_control(),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
            },
        ))
        .with_ability(Ability::as_long_as(
            Condition::Not(Box::new(Condition::YourTurn)),
            StaticAbility::ModifyPowerToughness {
                filter: creatures_you_control(),
                power: Amount::Fixed(0),
                toughness: Amount::Fixed(2),
            },
        ))
}
