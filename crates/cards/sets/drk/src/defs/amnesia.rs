use crate::ids::AMNESIA;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Amnesia: Target player reveals their hand and discards all nonland cards.
pub fn card() -> CardDefinition {
    let hand = || ObjectFilter::card_in_hand().controlled_by_target(0);
    CardDefinition::sorcery(AMNESIA, "Amnesia", "{3}{U}{U}{U}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::Reveal(Objects::Matching(hand())),
            Effect::DiscardObjects(Objects::Matching(hand().not_type(CardType::Land))),
        ]),
    )
}
