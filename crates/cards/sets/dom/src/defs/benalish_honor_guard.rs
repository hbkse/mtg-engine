use crate::helpers::*;
use crate::ids::BENALISH_HONOR_GUARD;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Benalish Honor Guard: This creature gets +1/+0 for each legendary creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BENALISH_HONOR_GUARD,
        "Benalish Honor Guard",
        "{1}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: count(creatures_you_control().supertype(Supertype::Legendary)),
        toughness: Amount::Fixed(0),
    }))
}
