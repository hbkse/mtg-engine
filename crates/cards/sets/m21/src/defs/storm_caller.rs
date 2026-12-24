use crate::helpers::*;
use crate::ids::STORM_CALLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Storm Caller: When this creature enters, it deals 2 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORM_CALLER,
        "Storm Caller",
        "{2}{R}",
        &["Ogre", "Shaman"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(damage_each_opponent(2))
            .with_text("When this creature enters, it deals 2 damage to each opponent."),
    )
}
