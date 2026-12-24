use crate::helpers::*;
use crate::ids::JUNIPER_ORDER_ADVOCATE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Juniper Order Advocate: As long as this creature is untapped, green creatures you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JUNIPER_ORDER_ADVOCATE,
        "Juniper Order Advocate",
        "{2}{W}",
        &["Human", "Knight"],
        1,
        2,
    )
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::permanent().tapped(false),
        },
        StaticAbility::ModifyPowerToughness {
            filter: creatures_you_control().color(Color::Green),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
}
