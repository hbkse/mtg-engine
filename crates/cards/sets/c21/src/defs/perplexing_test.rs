use crate::helpers::*;
use crate::ids::PERPLEXING_TEST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Perplexing Test: Choose one —
// • Return all creature tokens to their owners' hands.
// • Return all nontoken creatures to their owners' hands.
pub fn card() -> CardDefinition {
    let bounce =
        |token| Effect::ReturnToHand(Objects::Matching(ObjectFilter::creature().token(token)));
    CardDefinition::instant(PERPLEXING_TEST, "Perplexing Test", "{3}{U}{U}")
        .modal(vec![(vec![], bounce(true)), (vec![], bounce(false))])
}
