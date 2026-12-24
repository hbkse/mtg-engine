use crate::helpers::*;
use crate::ids::WAKEDANCER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Wakedancer: Morbid — When this creature enters, if a creature died this turn, create a 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WAKEDANCER, "Wakedancer", "{2}{B}", &["Human", "Shaman"], 2, 2).with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::creature_died_this_turn(),
            vec![],
            Effect::create_tokens(token("dka", token_ids::ZOMBIE_2_2_BLACK), 1),
        )
        .with_text("Morbid — When this creature enters, if a creature died this turn, create a 2/2 black Zombie creature token."),
    )
}
