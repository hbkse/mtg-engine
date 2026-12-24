use crate::ids::FAERIE_HARBINGER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Faerie Harbinger: Flash
// Flying
// When this creature enters, you may search your library for a Faerie card, reveal it, then shuffle and put that card on top.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FAERIE_HARBINGER,
        "Faerie Harbinger",
        "{3}{U}",
        &["Faerie", "Wizard"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(
                ObjectFilter::card_in_library().subtype("Faerie"),
                1,
                CardDestination::TopOfLibrary,
            )),
        })
        .with_text("When this creature enters, you may search your library for a Faerie card, reveal it, then shuffle and put that card on top."),
    )
}
