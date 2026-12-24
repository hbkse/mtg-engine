use crate::helpers::*;
use crate::ids::KONGMING_SLEEPING_DRAGON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Kongming, "Sleeping Dragon": Other creatures you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KONGMING_SLEEPING_DRAGON,
        "Kongming, \"Sleeping Dragon\"",
        "{2}{W}{W}",
        &["Human", "Advisor"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::anthem(creatures_you_control().other(), 1, 1))
}
