use crate::helpers::*;
use crate::ids::SEARCH_WARRANT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Search Warrant: Target player reveals their hand. You gain life equal to the number of cards in that player's hand.
pub fn card() -> CardDefinition {
    let hand = || ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0));
    CardDefinition::sorcery(SEARCH_WARRANT, "Search Warrant", "{W}{U}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::Reveal(Objects::Matching(hand())),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: count(hand()),
            },
        ]),
    )
}
