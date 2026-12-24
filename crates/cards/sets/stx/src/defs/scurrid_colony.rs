use crate::helpers::*;
use crate::ids::SCURRID_COLONY;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Scurrid Colony: Reach
// This creature gets +2/+2 as long as you control eight or more lands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCURRID_COLONY,
        "Scurrid Colony",
        "{1}{G}",
        &["Squirrel"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(Ability::as_long_as(
        control_at_least(ObjectFilter::permanent().with_type(CardType::Land), 8),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    ))
}
