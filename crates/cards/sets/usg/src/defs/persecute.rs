use crate::ids::PERSECUTE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Persecute: Choose a color. Target player reveals their hand and discards all cards of that color.
pub fn card() -> CardDefinition {
    let hand = || ObjectFilter::card_in_hand().controlled_by_target(0);
    CardDefinition::sorcery(PERSECUTE, "Persecute", "{2}{B}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::ChooseColor,
            Effect::Reveal(Objects::Matching(hand())),
            Effect::DiscardObjects(Objects::Matching(hand().chosen_color())),
        ]),
    )
}
