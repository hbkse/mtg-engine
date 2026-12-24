use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;

/// The Blackjack, a legendary 3/3 colorless Vehicle artifact token with
/// flying and crew 2.
pub fn token() -> CardDefinition {
    CardDefinition::artifact_token("The Blackjack", &["Vehicle"])
        .legendary()
        .with_pt(3, 3)
        .with_keywords(&[Flying])
        .with_ability(Ability::crew(2))
}
