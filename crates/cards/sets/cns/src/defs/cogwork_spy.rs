use crate::helpers::*;
use crate::ids::COGWORK_SPY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};

// Cogwork Spy: Reveal this card as you draft it. You may look at the next card drafted from this booster pack.
// Flying
pub fn card() -> CardDefinition {
    // Our games don't begin with a draft: "Reveal this card as you draft it. You may look at the next
    // card drafted from this booster pack." never applied.
    CardDefinition::creature(
        COGWORK_SPY,
        "Cogwork Spy",
        "{3}",
        &["Bird", "Construct"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(refers_to_the_draft())
    .with_keywords(&[Keyword::Flying])
}
