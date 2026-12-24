use crate::ids::SPHINX_MINDBREAKER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Sphinx Mindbreaker: Flying
// When this creature enters, each opponent mills ten cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPHINX_MINDBREAKER,
        "Sphinx Mindbreaker",
        "{5}{U}{U}",
        &["Sphinx"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::Mill {
            player: PlayerRef::EachOpponent,
            count: Amount::Fixed(10),
        })
        .with_text("When this creature enters, each opponent mills ten cards."),
    )
}
