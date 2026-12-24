use crate::helpers::*;
use crate::ids::GAVONY_IRONWRIGHT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Gavony Ironwright: Fateful hour — As long as you have 5 or less life, other creatures you control get +1/+4.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GAVONY_IRONWRIGHT,
        "Gavony Ironwright",
        "{2}{W}",
        &["Human", "Soldier"],
        1,
        4,
    )
    .with_ability(Ability::as_long_as(
        fateful_hour(),
        StaticAbility::ModifyPowerToughness {
            filter: creatures_you_control().other(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(4),
        },
    ))
}
