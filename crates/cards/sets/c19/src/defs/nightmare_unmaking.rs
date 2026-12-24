use crate::helpers::*;
use crate::ids::NIGHTMARE_UNMAKING;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Nightmare Unmaking: Choose one —
// • Exile each creature with power greater than the number of cards in your hand.
// • Exile each creature with power less than the number of cards in your hand.
pub fn card() -> CardDefinition {
    let exile = |which: ObjectFilter| (vec![], Effect::exile(Objects::Matching(which)));
    CardDefinition::sorcery(NIGHTMARE_UNMAKING, "Nightmare Unmaking", "{3}{B}{B}").modal(vec![
        // "Greater than" N is at least N + 1; "less than" N at most N - 1.
        exile(
            ObjectFilter::creature()
                .min_power_amount(Amount::Plus(Box::new(cards_in_your_hand()), 1)),
        ),
        exile(
            ObjectFilter::creature()
                .max_power_amount(Amount::Plus(Box::new(cards_in_your_hand()), -1)),
        ),
    ])
}
