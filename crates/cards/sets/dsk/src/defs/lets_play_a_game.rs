use crate::helpers::*;
use crate::ids::LETS_PLAY_A_GAME;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Let's Play a Game: Delirium — Choose one. If there are four or more card types among cards in your graveyard, choose one or more instead.
// • Creatures your opponents control get -1/-1 until end of turn.
// • Each opponent discards two cards.
// • Each opponent loses 3 life and you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LETS_PLAY_A_GAME, "Let's Play a Game", "{3}{B}")
        .modal(vec![
            (
                vec![],
                Effect::Pump {
                    what: Objects::Matching(opponents_creatures()),
                    power: Amount::Fixed(-1),
                    toughness: Amount::Fixed(-1),
                },
            ),
            (vec![], discard_for(2, PlayerRef::EachOpponent)),
            (vec![], drain(3)),
        ])
        // Rule 700.2d: "if [delirium], choose one or more instead".
        .choosing_more_if(delirium(), 1, 3)
}
