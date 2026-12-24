use crate::helpers::*;
use crate::ids::KITHKIN_GREATHEART;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Kithkin Greatheart: As long as you control a Giant, this creature gets +1/+1 and has first strike.
pub fn card() -> CardDefinition {
    let giant = || you_control_one(ObjectFilter::permanent().subtype("Giant"));
    CardDefinition::creature(
        KITHKIN_GREATHEART,
        "Kithkin Greatheart",
        "{1}{W}",
        &["Kithkin", "Soldier"],
        2,
        1,
    )
    .with_ability(self_static(
        giant(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
    .with_ability(self_static(
        giant(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
        },
    ))
}
