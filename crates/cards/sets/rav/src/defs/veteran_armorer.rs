use crate::helpers::*;
use crate::ids::VETERAN_ARMORER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Veteran Armorer: Other creatures you control get +0/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VETERAN_ARMORER,
        "Veteran Armorer",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: creatures_you_control().other(),
        power: Amount::Fixed(0),
        toughness: Amount::Fixed(1),
    }))
}
