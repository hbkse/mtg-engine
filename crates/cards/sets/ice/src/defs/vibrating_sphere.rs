use crate::helpers::*;
use crate::ids::VIBRATING_SPHERE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};

// Vibrating Sphere: During your turn, creatures you control get +2/+0.
// During turns other than yours, creatures you control get -0/-2.
pub fn card() -> CardDefinition {
    let yours = |power, toughness| StaticAbility::ModifyPowerToughness {
        filter: creatures_you_control(),
        power: Amount::Fixed(power),
        toughness: Amount::Fixed(toughness),
    };
    CardDefinition::artifact(VIBRATING_SPHERE, "Vibrating Sphere", "{4}")
        .with_ability(Ability::as_long_as(Condition::YourTurn, yours(2, 0)))
        .with_ability(Ability::as_long_as(
            Condition::Not(Box::new(Condition::YourTurn)),
            yours(0, -2),
        ))
}
