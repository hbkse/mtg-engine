use crate::helpers::*;
use crate::ids::HARDY_VETERAN;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::ObjectFilter;

// Hardy Veteran: During your turn, this creature gets +0/+2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARDY_VETERAN,
        "Hardy Veteran",
        "{1}{G}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(0),
            toughness: Amount::Fixed(2),
        },
    ))
}
