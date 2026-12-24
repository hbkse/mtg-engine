use crate::helpers::*;
use crate::ids::GRIXIS_GRIMBLADE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Grixis Grimblade: As long as you control another multicolored permanent, this creature gets +1/+1 and has deathtouch. (Any amount of damage it deals to a creature is enough to destroy that creature.).
pub fn card() -> CardDefinition {
    let condition = || you_control_one(ObjectFilter::permanent().multicolored().other());
    CardDefinition::creature(
        GRIXIS_GRIMBLADE,
        "Grixis Grimblade",
        "{U/R}{B}",
        &["Zombie", "Warrior"],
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
            ability: Box::new(Ability::Keyword(Keyword::Deathtouch)),
        },
    ))
}
