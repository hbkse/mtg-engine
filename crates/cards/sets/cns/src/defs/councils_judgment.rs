use crate::helpers::*;
use crate::ids::COUNCILS_JUDGMENT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Council's Judgment: Will of the council — Starting with you, each player votes for a nonland permanent you don't control. Exile each permanent with the most votes or tied for most votes.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(COUNCILS_JUDGMENT, "Council's Judgment", "{1}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::vote_for_object(nonland_permanent().opponent_controls()),
            Effect::exile(Objects::MostVoted),
        ]),
    )
}
