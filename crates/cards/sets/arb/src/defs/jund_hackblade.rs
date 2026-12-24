use crate::helpers::*;
use crate::ids::JUND_HACKBLADE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Jund Hackblade: As long as you control another multicolored permanent, this creature gets +1/+1 and has haste.
pub fn card() -> CardDefinition {
    let condition = || you_control_one(ObjectFilter::permanent().multicolored().other());
    CardDefinition::creature(
        JUND_HACKBLADE,
        "Jund Hackblade",
        "{B/G}{R}",
        &["Goblin", "Berserker"],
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
            ability: Box::new(Ability::Keyword(Keyword::Haste)),
        },
    ))
}
