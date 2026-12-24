use crate::helpers::*;
use crate::ids::COGWORK_GRINDER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;

// Cogwork Grinder: Draft this card face up.
// As you draft a card, you may remove it from the draft face down. (Those cards aren't in your card pool.)
// This creature enters with X +1/+1 counters on it, where X is the number of cards you removed from the draft with cards named Cogwork Grinder.
pub fn card() -> CardDefinition {
    // Our games don't begin with a draft: "As you draft a card, you may remove it from the draft face
    // down." never applied.
    CardDefinition::creature(
        COGWORK_GRINDER,
        "Cogwork Grinder",
        "{6}",
        &["Construct"],
        0,
        0,
    )
    .also_type(CardType::Artifact)
    .with_ability(refers_to_the_draft())
    // "X +1/+1 counters, where X is the number of cards you removed from the
    // draft": none were.
    .with_ability(enters_with_plus_one_counters(Amount::Fixed(0)))
}
