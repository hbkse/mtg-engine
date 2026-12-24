use crate::helpers::*;
use crate::ids::PREDATORS_HOWL;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Predator's Howl: Create a 2/2 green Wolf creature token.
// Morbid — Create three 2/2 green Wolf creature tokens instead if a creature died this turn.
pub fn card() -> CardDefinition {
    let wolves = |n| Effect::create_tokens(token("cns", token_ids::WOLF_2_2_GREEN), n);
    CardDefinition::instant(PREDATORS_HOWL, "Predator's Howl", "{3}{G}").spell(
        vec![],
        Effect::if_else(Condition::creature_died_this_turn(), wolves(3), wolves(1)),
    )
}
