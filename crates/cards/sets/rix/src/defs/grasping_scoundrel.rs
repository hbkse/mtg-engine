use crate::helpers::*;
use crate::ids::GRASPING_SCOUNDREL;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Grasping Scoundrel: This creature gets +1/+0 as long as it's attacking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRASPING_SCOUNDREL,
        "Grasping Scoundrel",
        "{B}",
        &["Human", "Pirate"],
        1,
        1,
    )
    .with_ability(self_static(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::attached_self().attacking(),
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ))
}
