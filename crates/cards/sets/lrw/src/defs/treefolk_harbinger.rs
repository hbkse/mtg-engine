use crate::ids::TREEFOLK_HARBINGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Treefolk Harbinger: When this creature enters, you may search your library for a Treefolk or Forest card, reveal it, then shuffle and put that card on top.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TREEFOLK_HARBINGER,
        "Treefolk Harbinger",
        "{G}",
        &["Treefolk", "Druid"],
        0,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(
                ObjectFilter::card_in_library()
                    .subtype("Treefolk")
                    .subtype("Forest"),
                1,
                CardDestination::TopOfLibrary,
            )),
        })
        .with_text("When this creature enters, you may search your library for a Treefolk or Forest card, reveal it, then shuffle and put that card on top."),
    )
}
