use crate::helpers::*;
use crate::ids::RAZORFIELD_RHINO;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Razorfield Rhino: Metalcraft — This creature gets +2/+2 as long as you control three or more artifacts.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAZORFIELD_RHINO,
        "Razorfield Rhino",
        "{6}",
        &["Rhino"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(self_static(
        metalcraft(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    ))
}
