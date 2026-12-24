use crate::helpers::*;
use crate::ids::PYRETIC_HUNTER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Pyretic Hunter: Reveal this card as you draft it and note how many cards you've drafted this draft round, including this card.
// Menace (This creature can't be blocked except by two or more creatures.)
// This creature enters with X +1/+1 counters on it, where X is the highest number you noted for cards named Pyretic Hunter.
pub fn card() -> CardDefinition {
    // Our games don't begin with a draft: "Reveal this card as you draft it and note how many cards
    // you've drafted this draft round" never applied.
    CardDefinition::creature(
        PYRETIC_HUNTER,
        "Pyretic Hunter",
        "{4}{R}",
        &["Elemental", "Cat"],
        0,
        0,
    )
    .with_ability(refers_to_the_draft())
    .with_keywords(&[Keyword::Menace])
    // "X +1/+1 counters, where X is the highest number you noted": 0.
    .with_ability(enters_with_plus_one_counters(Amount::Fixed(0)))
}
