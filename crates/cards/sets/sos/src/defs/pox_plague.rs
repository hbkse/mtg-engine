use crate::ids::POX_PLAGUE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Pox Plague: Each player loses half their life, then discards half the cards in their hand, then sacrifices half the permanents they control of their choice. Round down each time.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(POX_PLAGUE, "Pox Plague", "{B}{B}{B}{B}{B}").spell(vec![], {
        let half = |amount: Amount| Amount::Half {
            of: Box::new(amount),
            round_up: false,
        };
        let count = |filter: ObjectFilter| Amount::Aggregate {
            over: Objects::Matching(filter),
            what: Aggregate::Count,
        };
        // Rule 101.4: each step is done by every player at once, each with
        // their own number (the players choose in turn order).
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
                filter: ObjectFilter::permanent(),
                count: half(count(ObjectFilter::permanent().controlled_by_that_player())),
            },
        ])
    })
}
