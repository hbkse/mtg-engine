use crate::ids::SPHINX_OF_UTHUUN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef};

// Sphinx of Uthuun: Flying
// When this creature enters, reveal the top five cards of your library. An opponent separates those cards into two piles. Put one pile into your hand and the other into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPHINX_OF_UTHUUN,
        "Sphinx of Uthuun",
        "{5}{U}{U}",
        &["Sphinx"],
        5,
        6,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::ChosenBy {
            chooser: PlayerRef::EachOpponent,
            effect: Box::new(Effect::separate_piles(CardSource::TopOfLibrary(5), PlayerRef::Controller, CardDestination::Hand, CardDestination::Graveyard)),
        })
        .with_text("When this creature enters, reveal the top five cards of your library. An opponent separates those cards into two piles. Put one pile into your hand and the other into your graveyard."),
    )
}
