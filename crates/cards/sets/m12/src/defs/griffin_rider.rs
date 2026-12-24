use crate::helpers::*;
use crate::ids::GRIFFIN_RIDER;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Griffin Rider: As long as you control a Griffin creature, this creature gets +3/+3 and has flying.
pub fn card() -> CardDefinition {
    let griffin = || you_control_one(creatures_you_control().subtype("Griffin"));
    CardDefinition::creature(
        GRIFFIN_RIDER,
        "Griffin Rider",
        "{1}{W}",
        &["Human", "Knight"],
        1,
        1,
    )
    .with_ability(Ability::as_long_as(
        griffin(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(3),
            toughness: Amount::Fixed(3),
        },
    ))
    .with_ability(Ability::as_long_as(
        griffin(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Flying)),
        },
    ))
}
