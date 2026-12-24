use crate::helpers::*;
use crate::ids::GUARDIAN_OF_THE_GREAT_CONDUIT;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Reach, Vigilance},
    StaticAbility,
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Guardian of the Great Conduit: Reach (This creature can block creatures with flying.)
// As long as you control a Nissa planeswalker, this creature gets +2/+0 and has vigilance. (Attacking doesn't cause it to tap.)
pub fn card() -> CardDefinition {
    let nissa = || {
        control_at_least(
            ObjectFilter::permanent()
                .with_type(CardType::Planeswalker)
                .subtype("Nissa"),
            1,
        )
    };
    CardDefinition::creature(
        GUARDIAN_OF_THE_GREAT_CONDUIT,
        "Guardian of the Great Conduit",
        "{3}{G}",
        &["Elemental"],
        2,
        4,
    )
    .with_keywords(&[Reach])
    .with_ability(Ability::as_long_as(
        nissa(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(Ability::as_long_as(
        nissa(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Vigilance)),
        },
    ))
}
