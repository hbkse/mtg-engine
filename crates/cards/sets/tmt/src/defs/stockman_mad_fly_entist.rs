use crate::helpers::*;
use crate::ids::STOCKMAN_MAD_FLY_ENTIST;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;

// Stockman, Mad Fly-entist: Flying
// When Stockman enters, draw a card, then discard a card.
// Islandcycling {2} ({2}, Discard this card: Search your library for an Island card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STOCKMAN_MAD_FLY_ENTIST,
        "Stockman, Mad Fly-entist",
        "{4}{U}",
        &["Insect", "Mutant", "Scientist"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], loot())
            .with_text("When Stockman enters, draw a card, then discard a card."),
    )
    .with_ability(Ability::typecycling("Island", "{2}"))
}
