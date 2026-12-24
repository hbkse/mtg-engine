use crate::ids::CROOKED_CUSTODIAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Crooked Custodian: This creature enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CROOKED_CUSTODIAN,
        "Crooked Custodian",
        "{1}{B}",
        &["Ogre", "Rogue"],
        3,
        2,
    )
    .with_ability(Ability::enters_tapped())
}
