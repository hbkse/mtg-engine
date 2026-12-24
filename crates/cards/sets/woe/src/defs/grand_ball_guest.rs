use crate::helpers::*;
use crate::ids::GRAND_BALL_GUEST;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Grand Ball Guest: Celebration — This creature gets +1/+1 and has trample as long as two or more nonland permanents entered the battlefield under your control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAND_BALL_GUEST,
        "Grand Ball Guest",
        "{1}{R}",
        &["Human", "Peasant"],
        2,
        2,
    )
    .with_ability(self_static(
        celebration(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
    .with_ability(self_static(
        celebration(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Trample)),
        },
    ))
}
