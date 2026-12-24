use crate::ids::TRAPFINDERS_TRICK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Trapfinder's Trick: Target player reveals their hand and discards all Trap cards.
pub fn card() -> CardDefinition {
    let hand = || ObjectFilter::card_in_hand().controlled_by_target(0);
    CardDefinition::sorcery(TRAPFINDERS_TRICK, "Trapfinder's Trick", "{1}{U}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::Reveal(Objects::Matching(hand())),
            Effect::DiscardObjects(Objects::Matching(hand().subtype("Trap"))),
        ]),
    )
}
