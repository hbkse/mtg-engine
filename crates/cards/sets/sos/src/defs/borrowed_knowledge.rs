use crate::helpers::*;
use crate::ids::BORROWED_KNOWLEDGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Borrowed Knowledge: Choose one —
// • Discard your hand, then draw cards equal to the number of cards in target opponent's hand.
// • Discard your hand, then draw cards equal to the number of cards discarded this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BORROWED_KNOWLEDGE, "Borrowed Knowledge", "{2}{R}{W}").modal(vec![
        (
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                discard_your_hand(),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: count(ObjectFilter::card_in_hand().controlled_by_target(0)),
                },
            ]),
        ),
        (
            vec![],
            Effect::seq(vec![
                discard_your_hand().named("discarded"),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::named("discarded"),
                },
            ]),
        ),
    ])
}

/// "Discard your hand" (rule 701.9a).
fn discard_your_hand() -> Effect {
    Effect::Discard {
        player: PlayerRef::Controller,
        count: None,
    }
}
