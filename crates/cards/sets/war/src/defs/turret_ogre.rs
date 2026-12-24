use crate::helpers::*;
use crate::ids::TURRET_OGRE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;

// Turret Ogre: Reach.
// When this creature enters, if you control another creature with power 4 or greater, this creature deals 2 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TURRET_OGRE,
        "Turret Ogre",
        "{3}{R}",
        &["Ogre", "Warrior"],
        4,
        3,
    )
    .with_keywords(&[Reach])
    .with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::this_enters(),
            you_control_one(creatures_you_control().other().min_power(4)),
            vec![],
            damage_each_opponent(2),
        )
        .with_text("When this creature enters, if you control another creature with power 4 or greater, this creature deals 2 damage to each opponent."),
    )
}
