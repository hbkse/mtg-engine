use crate::helpers::*;
use crate::ids::VORTEX_RUNNER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Vortex Runner: As long as you control eight or more lands, this creature gets +1/+0 and can't be blocked.
pub fn card() -> CardDefinition {
    let eight = || control_at_least(ObjectFilter::permanent().with_type(CardType::Land), 8);
    CardDefinition::creature(
        VORTEX_RUNNER,
        "Vortex Runner",
        "{2}{U}",
        &["Human", "Wizard"],
        2,
        3,
    )
    .with_ability(Ability::as_long_as(
        eight(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(Ability::as_long_as(
        eight(),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        },
    ))
}
