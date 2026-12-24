use crate::helpers::*;
use crate::ids::SEASON_OF_LOSS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::ObjectFilter;

// Season of Loss: Choose up to five {P} worth of modes. You may choose the same mode more than once.
// {P} — Each player sacrifices a creature of their choice.
// {P}{P} — Draw a card for each creature that died under your control this turn.
// {P}{P}{P} — Each opponent loses X life, where X is the number of creature cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SEASON_OF_LOSS, "Season of Loss", "{3}{B}{B}").pawprint_modes(
        5,
        vec![
            (
                1,
                vec![],
                Effect::PlayerSacrifices {
                    // Rule 101.4: each player chooses in turn order, then all of them
                    // are sacrificed at once.
                    player: PlayerRef::EachPlayer,
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                },
            ),
            (
                2,
                vec![],
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    // Rule 700.4: "died under your control", as it last
                    // existed on the battlefield (603.10a).
                    count: Amount::CountEvents {
                        event: EventFilter::dies(creatures_you_control()),
                        window: Window::ThisTurn,
                    },
                },
            ),
            (
                3,
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: count(creature_card_in_your_graveyard()),
                },
            ),
        ],
    )
}
