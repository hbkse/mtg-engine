use crate::ids::KITHKIN_HARBINGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Kithkin Harbinger: When this creature enters, you may search your library for a Kithkin card, reveal it, then shuffle and put that card on top.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KITHKIN_HARBINGER,
        "Kithkin Harbinger",
        "{2}{W}",
        &["Kithkin", "Wizard"],
        1,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(
                ObjectFilter::card_in_library().subtype("Kithkin"),
                1,
                CardDestination::TopOfLibrary,
            )),
        })
        .with_text("When this creature enters, you may search your library for a Kithkin card, reveal it, then shuffle and put that card on top."),
    )
}
