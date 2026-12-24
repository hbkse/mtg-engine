use crate::helpers::*;
use crate::ids::ANIMUS_OF_PREDATION;
use mtg_engine_core::card::CardDefinition;

// Animus of Predation: Draft this card face up.
// As you draft a card, you may remove it from the draft face up. (It isn't in your card pool.)
// If you removed a creature card with flying from the draft with cards named Animus of Predation, this creature has flying. The same is true for first strike, double strike, deathtouch, haste, hexproof, indestructible, lifelink, menace, reach, and vigilance.
pub fn card() -> CardDefinition {
    // No card was removed from a draft, so "If you removed a creature card with
    // flying from the draft with cards named Animus of Predation, this creature
    // has flying" (and so on) gives it nothing.
    CardDefinition::creature(
        ANIMUS_OF_PREDATION,
        "Animus of Predation",
        "{4}{G}",
        &["Avatar"],
        4,
        4,
    )
    .with_ability(refers_to_the_draft())
}
