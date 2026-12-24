use crate::helpers::*;
use crate::ids::FRAYING_OMNIPOTENCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Fraying Omnipotence: Each player loses half their life, then discards half the cards in their hand, then sacrifices half the creatures they control of their choice. Round up each time.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FRAYING_OMNIPOTENCE, "Fraying Omnipotence", "{3}{B}{B}").spell(
        vec![],
        {
            // Rule 107.1a: the text says to round up.
            let half = |amount: Amount| Amount::Half {
                of: Box::new(amount),
                round_up: true,
            };
            // Rules 101.4 / 608.2c: each part is one instruction to every
            // player ("that player" is the one each part is for): they
            // choose in turn order, then perform it together.
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::EachPlayer,
                    amount: half(Amount::LifeOf(PlayerRef::ThatPlayer)),
                },
                Effect::Discard {
                    player: PlayerRef::EachPlayer,
                    count: Some(half(count(
                        ObjectFilter::card_in_hand().controlled_by_that_player(),
                    ))),
                },
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachPlayer,
                    filter: ObjectFilter::creature(),
                    count: half(count(ObjectFilter::creature().controlled_by_that_player())),
                },
            ])
        },
    )
}
