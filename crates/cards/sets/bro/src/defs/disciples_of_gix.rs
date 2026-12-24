use crate::ids::DISCIPLES_OF_GIX;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Disciples of Gix: When this creature enters, search your library for up to three artifact cards, put them into your graveyard, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DISCIPLES_OF_GIX,
        "Disciples of Gix",
        "{4}{B}{B}",
        &["Phyrexian", "Human"],
        4,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::search_library(
            ObjectFilter::card_in_library().with_type(CardType::Artifact),
            3,
            CardDestination::Graveyard,
        ))
        .with_text("When this creature enters, search your library for up to three artifact cards, put them into your graveyard, then shuffle."),
    )
}
