use crate::ids::ZOMBIE_OGRE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Zombie Ogre: At the beginning of your end step, if a creature died this turn, venture into the dungeon. (Enter the first room or advance to the next room.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZOMBIE_OGRE, "Zombie Ogre", "{3}{B}{B}", &["Zombie", "Ogre"], 3, 5)
        // Rule 603.4.
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                Condition::creature_died_this_turn(),
                vec![],
                Effect::venture(),
            )
            .with_text("At the beginning of your end step, if a creature died this turn, venture into the dungeon."),
        )
}
