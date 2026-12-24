use crate::ids::FLAMEKIN_HARBINGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Flamekin Harbinger: When this creature enters, you may search your library for an Elemental card, reveal it, then shuffle and put that card on top.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLAMEKIN_HARBINGER,
        "Flamekin Harbinger",
        "{R}",
        &["Elemental", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(
                ObjectFilter::card_in_library().subtype("Elemental"),
                1,
                CardDestination::TopOfLibrary,
            )),
        })
        .with_text("When this creature enters, you may search your library for an Elemental card, reveal it, then shuffle and put that card on top."),
    )
}
