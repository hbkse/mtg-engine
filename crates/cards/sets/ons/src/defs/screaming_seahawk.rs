use crate::helpers::*;
use crate::ids::SCREAMING_SEAHAWK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Screaming Seahawk: Flying
// When this creature enters, you may search your library for a card named Screaming Seahawk, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCREAMING_SEAHAWK,
        "Screaming Seahawk",
        "{4}{U}",
        &["Bird"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(may_search_for_named("Screaming Seahawk"))
            .with_text("When this creature enters, you may search your library for a card named Screaming Seahawk, reveal it, put it into your hand, then shuffle."),
    )
}
