use crate::ids::MERROW_HARBINGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Merrow Harbinger: Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
// When this creature enters, you may search your library for a Merfolk card, reveal it, then shuffle and put that card on top.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERROW_HARBINGER,
        "Merrow Harbinger",
        "{3}{U}",
        &["Merfolk", "Wizard"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Islandwalk])
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(
                ObjectFilter::card_in_library().subtype("Merfolk"),
                1,
                CardDestination::TopOfLibrary,
            )),
        })
        .with_text("When this creature enters, you may search your library for a Merfolk card, reveal it, then shuffle and put that card on top."),
    )
}
