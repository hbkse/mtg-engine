use crate::helpers::*;
use crate::ids::BAD_DEAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Bad Deal: You draw two cards and each opponent discards two cards. Each player loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BAD_DEAL, "Bad Deal", "{4}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(2),
            discard_for(2, PlayerRef::EachOpponent),
            lose(2, PlayerRef::EachPlayer),
        ]),
    )
}
