use crate::ids::SHATTER_ASSUMPTIONS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Shatter Assumptions: Choose one —
// • Target opponent reveals their hand and discards all colorless nonland cards.
// • Target opponent reveals their hand and discards all multicolored cards.
pub fn card() -> CardDefinition {
    let hand = || ObjectFilter::card_in_hand().controlled_by_target(0);
    let discards_all = |cards: ObjectFilter| {
        (
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::Reveal(Objects::Matching(hand())),
                Effect::DiscardObjects(Objects::Matching(cards)),
            ]),
        )
    };
    CardDefinition::sorcery(SHATTER_ASSUMPTIONS, "Shatter Assumptions", "{1}{B}{B}").modal(vec![
        discards_all(hand().colorless().not_type(CardType::Land)),
        discards_all(hand().multicolored()),
    ])
}
