use crate::helpers::*;
use crate::ids::UPRISER_RENEGADE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Upriser Renegade: This creature gets +2/+0 for each other modified creature you control. (Equipment, Auras you control, and counters are modifications.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UPRISER_RENEGADE,
        "Upriser Renegade",
        "{1}{R}",
        &["Human", "Samurai"],
        1,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        // Rule 700.9: modified.
        power: Amount::Scaled(
            Box::new(count(creatures_you_control().modified(true).other())),
            2,
        ),
        toughness: Amount::Fixed(0),
    }))
}
