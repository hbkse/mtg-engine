use crate::helpers::*;
use crate::ids::BANT_SUREBLADE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bant Sureblade: As long as you control another multicolored permanent, this creature gets +1/+1 and has first strike.
pub fn card() -> CardDefinition {
    let condition = || you_control_one(ObjectFilter::permanent().multicolored().other());
    CardDefinition::creature(
        BANT_SUREBLADE,
        "Bant Sureblade",
        "{G/U}{W}",
        &["Human", "Soldier"],
        2,
        1,
    )
    .with_ability(Ability::as_long_as(
        condition(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
    .with_ability(Ability::as_long_as(
        condition(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
        },
    ))
}
