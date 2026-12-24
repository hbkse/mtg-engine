use crate::helpers::*;
use crate::ids::SMUGGLER_CAPTAIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};

// Smuggler Captain: Draft this card face up.
// As you draft a card, you may reveal it, note its name, then turn this card face down.
// When this creature enters, you may search your library for a card with a name you noted for cards named Smuggler Captain, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    // Our games don't begin with a draft: "As you draft a card, you may reveal it, note its name, then
    // turn this card face down." never applied.
    CardDefinition::creature(
        SMUGGLER_CAPTAIN,
        "Smuggler Captain",
        "{3}{B}",
        &["Human", "Pirate"],
        2,
        2,
    )
    .with_ability(refers_to_the_draft())
    .with_ability(
        // No name was noted, so nothing is found; the library may still be
        // searched and shuffled.
        Ability::when_enters(may(Effect::search_library(
            no_card_noted(),
            1,
            CardDestination::Hand,
        )))
        .with_text("When this creature enters, you may search your library for a card with a name you noted for cards named Smuggler Captain, reveal it, put it into your hand, then shuffle."),
    )
}
