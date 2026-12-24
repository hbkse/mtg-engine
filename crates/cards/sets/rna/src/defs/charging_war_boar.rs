use crate::helpers::*;
use crate::ids::CHARGING_WAR_BOAR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Charging War Boar: Haste (This creature can attack and {T} as soon as it comes under your control.)
// As long as you control a Domri planeswalker, this creature gets +1/+1 and has trample. (It can deal excess damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    let domri = || {
        you_control_one(
            ObjectFilter::permanent()
                .with_type(CardType::Planeswalker)
                .subtype("Domri")
                .you_control(),
        )
    };
    CardDefinition::creature(
        CHARGING_WAR_BOAR,
        "Charging War Boar",
        "{1}{R}{G}",
        &["Boar"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(self_static(
        domri(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
    .with_ability(self_static(
        domri(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Trample)),
        },
    ))
}
