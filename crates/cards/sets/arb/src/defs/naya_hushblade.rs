use crate::helpers::*;
use crate::ids::NAYA_HUSHBLADE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Naya Hushblade: As long as you control another multicolored permanent, this creature gets +1/+1 and has shroud. (It can't be the target of spells or abilities.).
pub fn card() -> CardDefinition {
    let condition = || you_control_one(ObjectFilter::permanent().multicolored().other());
    CardDefinition::creature(
        NAYA_HUSHBLADE,
        "Naya Hushblade",
        "{R/W}{G}",
        &["Elf", "Rogue"],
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
            ability: Box::new(Ability::Keyword(Keyword::Shroud)),
        },
    ))
}
