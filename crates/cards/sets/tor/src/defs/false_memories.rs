use crate::helpers::*;
use crate::ids::FALSE_MEMORIES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// False Memories: Mill seven cards. At the beginning of the next end step, exile seven cards from your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FALSE_MEMORIES, "False Memories", "{1}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(7),
            },
            at_next_end_step(exile_from_graveyard(PlayerRef::Controller, 7)),
        ]),
    )
}
