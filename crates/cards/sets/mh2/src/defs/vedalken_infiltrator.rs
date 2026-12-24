use crate::helpers::{metalcraft, self_static};
use crate::ids::VEDALKEN_INFILTRATOR;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Vedalken Infiltrator: This creature can't be blocked.
// Metalcraft — This creature gets +1/+0 as long as you control three or more artifacts.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VEDALKEN_INFILTRATOR,
        "Vedalken Infiltrator",
        "{1}{U}",
        &["Vedalken", "Rogue"],
        1,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
    .with_ability(self_static(
        metalcraft(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ))
}
