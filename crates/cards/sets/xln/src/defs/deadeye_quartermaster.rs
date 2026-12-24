use crate::ids::DEADEYE_QUARTERMASTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Deadeye Quartermaster: When this creature enters, you may search your library for an Equipment or Vehicle card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEADEYE_QUARTERMASTER,
        "Deadeye Quartermaster",
        "{3}{U}",
        &["Human", "Pirate"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(
                ObjectFilter::card_in_library()
                    .subtype("Equipment")
                    .subtype("Vehicle"),
                1,
                CardDestination::Hand,
            )),
        })
        .with_text("When this creature enters, you may search your library for an Equipment or Vehicle card, reveal it, put it into your hand, then shuffle."),
    )
}
