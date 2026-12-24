use crate::helpers::*;
use crate::ids::LIU_BEI_LORD_OF_SHU;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Liu Bei, Lord of Shu: Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
// Liu Bei gets +2/+2 as long as you control a permanent named Guan Yu, Sainted Warrior or a permanent named Zhang Fei, Fierce Warrior.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIU_BEI_LORD_OF_SHU,
        "Liu Bei, Lord of Shu",
        "{3}{W}{W}",
        &["Human", "Soldier"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Horsemanship])
    .with_ability(Ability::as_long_as(
        you_control_one(ObjectFilter::permanent().any_of(vec![
            ObjectFilter::permanent().named("Guan Yu, Sainted Warrior"),
            ObjectFilter::permanent().named("Zhang Fei, Fierce Warrior"),
        ])),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    ))
}
