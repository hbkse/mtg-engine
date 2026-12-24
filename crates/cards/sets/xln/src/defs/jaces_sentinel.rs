use crate::helpers::*;
use crate::ids::JACES_SENTINEL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Jace's Sentinel: As long as you control a Jace planeswalker, this creature gets +1/+0 and can't be blocked.
pub fn card() -> CardDefinition {
    let jace = || {
        you_control_one(
            ObjectFilter::permanent()
                .with_type(CardType::Planeswalker)
                .subtype("Jace")
                .you_control(),
        )
    };
    CardDefinition::creature(
        JACES_SENTINEL,
        "Jace's Sentinel",
        "{1}{U}",
        &["Merfolk", "Warrior"],
        1,
        3,
    )
    .with_ability(self_static(
        jace(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(self_static(
        jace(),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        },
    ))
}
