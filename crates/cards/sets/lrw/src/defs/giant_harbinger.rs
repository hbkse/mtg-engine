use crate::ids::GIANT_HARBINGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Giant Harbinger: When this creature enters, you may search your library for a Giant card, reveal it, then shuffle and put that card on top.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIANT_HARBINGER,
        "Giant Harbinger",
        "{4}{R}",
        &["Giant", "Shaman"],
        3,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(
                ObjectFilter::card_in_library().subtype("Giant"),
                1,
                CardDestination::TopOfLibrary,
            )),
        })
        .with_text("When this creature enters, you may search your library for a Giant card, reveal it, then shuffle and put that card on top."),
    )
}
