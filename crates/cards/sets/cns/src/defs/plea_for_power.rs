use crate::ids::PLEA_FOR_POWER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};

// Plea for Power: Will of the council — Starting with you, each player votes for time or knowledge. If time gets more votes, take an extra turn after this one. If knowledge gets more votes or the vote is tied, draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PLEA_FOR_POWER, "Plea for Power", "{3}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::vote(&["time", "knowledge"]),
            Effect::If {
                condition: Condition::more_votes(0, 1),
                then: Box::new(Effect::ExtraTurn {
                    player: PlayerRef::Controller,
                    rules: vec![],
                }),
                otherwise: Some(Box::new(Effect::draw(3))),
            },
        ]),
    )
}
