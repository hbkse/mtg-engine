use crate::helpers::*;
use crate::ids::SADDLED_RIMESTAG;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Saddled Rimestag: This creature gets +2/+2 as long as you had another creature enter the battlefield under your control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SADDLED_RIMESTAG,
        "Saddled Rimestag",
        "{1}{G}",
        &["Elk"],
        2,
        2,
    )
    .with_supertype(Supertype::Snow)
    .with_ability(Ability::as_long_as(
        Condition::happened_this_turn(EventFilter::enters(creatures_you_control().other())),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    ))
}
