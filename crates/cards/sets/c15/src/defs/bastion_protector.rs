use crate::helpers::*;
use crate::ids::BASTION_PROTECTOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Bastion Protector: Commander creatures you control get +2/+2 and have indestructible.
pub fn card() -> CardDefinition {
    // Rule 903.3: a creature that's someone's commander.
    let commanders = || creatures_you_control().commander();
    CardDefinition::creature(
        BASTION_PROTECTOR,
        "Bastion Protector",
        "{2}{W}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .with_ability(Ability::anthem(commanders(), 2, 2))
    .with_ability(Ability::grant(commanders(), Keyword::Indestructible))
}
