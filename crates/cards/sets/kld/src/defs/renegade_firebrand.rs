use crate::helpers::*;
use crate::ids::RENEGADE_FIREBRAND;
use mtg_engine_core::ability::{Ability, Keyword::FirstStrike, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Renegade Firebrand: As long as you control a Chandra planeswalker, this creature gets +1/+0 and has first strike. (It deals combat damage before creatures without first strike.)
pub fn card() -> CardDefinition {
    let chandra = || {
        control_at_least(
            ObjectFilter::permanent()
                .with_type(CardType::Planeswalker)
                .subtype("Chandra"),
            1,
        )
    };
    CardDefinition::creature(
        RENEGADE_FIREBRAND,
        "Renegade Firebrand",
        "{2}{R}",
        &["Human", "Warrior"],
        3,
        2,
    )
    .with_ability(Ability::as_long_as(
        chandra(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(Ability::as_long_as(
        chandra(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(FirstStrike)),
        },
    ))
}
