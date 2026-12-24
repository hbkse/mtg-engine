use crate::helpers::*;
use crate::ids::DARU_CAVALIER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Daru Cavalier: First strike
// When this creature enters, you may search your library for a card named Daru Cavalier, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARU_CAVALIER,
        "Daru Cavalier",
        "{3}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::when_enters(may_search_for_named("Daru Cavalier"))
            .with_text("When this creature enters, you may search your library for a card named Daru Cavalier, reveal it, put it into your hand, then shuffle."),
    )
}
