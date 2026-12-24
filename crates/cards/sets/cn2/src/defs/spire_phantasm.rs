use crate::helpers::*;
use crate::ids::SPIRE_PHANTASM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Spire Phantasm: Reveal this card as you draft it. The next time a player drafts a card from this booster pack, guess that card's name. Then that player reveals the drafted card.
// Flying
// When this creature enters, if you guessed correctly for a card named Spire Phantasm, draw a card.
pub fn card() -> CardDefinition {
    // No guess was made as it was drafted, so "When this creature enters, if you
    // guessed correctly for a card named Spire Phantasm, draw a card" never
    // triggers (rule 603.4).
    CardDefinition::creature(
        SPIRE_PHANTASM,
        "Spire Phantasm",
        "{2}{U}{U}",
        &["Gargoyle", "Illusion"],
        3,
        2,
    )
    .with_ability(refers_to_the_draft())
    .with_keywords(&[Keyword::Flying])
}
