use crate::helpers::*;
use crate::ids::BITE_OF_THE_BLACK_ROSE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};

// Bite of the Black Rose: Will of the council — Starting with you, each player votes for sickness or psychosis. If sickness gets more votes, creatures your opponents control get -2/-2 until end of turn. If psychosis gets more votes or the vote is tied, each opponent discards two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BITE_OF_THE_BLACK_ROSE, "Bite of the Black Rose", "{3}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::vote(&["sickness", "psychosis"]),
            Effect::If {
                condition: Condition::more_votes(0, 1),
                then: Box::new(Effect::pump(
                    Objects::Matching(opponents_creatures()),
                    -2,
                    -2,
                )),
                otherwise: Some(Box::new(discard_for(2, PlayerRef::EachOpponent))),
            },
        ]),
    )
}
