use crate::ids::EXPROPRIATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Expropriate: Council's dilemma — Starting with you, each player votes for time or money. For each time vote, take an extra turn after this one. For each money vote, choose a permanent owned by the voter and gain control of it. Exile Expropriate.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXPROPRIATE, "Expropriate", "{7}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::vote(&["time", "money"]),
            Effect::for_each_vote(
                0,
                Effect::ExtraTurn {
                    player: PlayerRef::Controller,
                    rules: vec![],
                },
            ),
            Effect::for_each_vote(
                1,
                Effect::seq(vec![
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::permanent().owned_by(ControllerFilter::ThatPlayer),
                        1,
                    )
                    .named("chosen"),
                    Effect::GainControl {
                        what: Objects::named("chosen"),
                        player: PlayerRef::Controller,
                        until_end_of_turn: false,
                    },
                ]),
            ),
            // Rule 608.2n: exiled as part of its resolution.
            Effect::exile(Objects::This),
        ]),
    )
}
