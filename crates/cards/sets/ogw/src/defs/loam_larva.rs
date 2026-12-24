use crate::ids::LOAM_LARVA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Loam Larva: When this creature enters, you may search your library for a basic land card, reveal it, then shuffle and put that card on top.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LOAM_LARVA, "Loam Larva", "{1}{G}", &["Insect"], 1, 3).with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(
                ObjectFilter::basic_land_card_in_library(),
                1,
                CardDestination::TopOfLibrary,
            )),
        })
        .with_text("When this creature enters, you may search your library for a basic land card, reveal it, then shuffle and put that card on top."),
    )
}
