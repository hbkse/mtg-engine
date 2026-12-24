use crate::helpers::*;
use crate::ids::LURKING_AUTOMATON;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;

// Lurking Automaton: Reveal this card as you draft it and note how many cards you've drafted this draft round, including this card.
// This creature enters with X +1/+1 counters on it, where X is the highest number you noted for cards named Lurking Automaton.
pub fn card() -> CardDefinition {
    // Our games don't begin with a draft: "Reveal this card as you draft it and note how many cards
    // you've drafted this draft round" never applied.
    CardDefinition::creature(
        LURKING_AUTOMATON,
        "Lurking Automaton",
        "{5}",
        &["Construct"],
        0,
        0,
    )
    .also_type(CardType::Artifact)
    .with_ability(refers_to_the_draft())
    // "X +1/+1 counters, where X is the highest number you noted": 0.
    .with_ability(enters_with_plus_one_counters(Amount::Fixed(0)))
}
