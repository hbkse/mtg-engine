use crate::ids::BOGGART_HARBINGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Boggart Harbinger: When this creature enters, you may search your library for a Goblin card, reveal it, then shuffle and put that card on top.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOGGART_HARBINGER,
        "Boggart Harbinger",
        "{2}{B}",
        &["Goblin", "Shaman"],
        2,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(
                ObjectFilter::card_in_library().subtype("Goblin"),
                1,
                CardDestination::TopOfLibrary,
            )),
        })
        .with_text("When this creature enters, you may search your library for a Goblin card, reveal it, then shuffle and put that card on top."),
    )
}
