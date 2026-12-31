use crate::ids::QUANDRIX_CULTIVATOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Quandrix Cultivator: When this creature enters, you may search your library for a basic Forest or Island card, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(QUANDRIX_CULTIVATOR, "Quandrix Cultivator", "{1}{G}{G/U}{U}", &["Turtle", "Druid"], 3, 4)
        .with_ability(
            Ability::when_enters(Effect::Optional { effect: Box::new(Effect::search_library(
                ObjectFilter::basic_land_card_in_library()
                    .subtype("Forest")
                    .subtype("Island"),
                1,
                CardDestination::Battlefield,
            )) })
            .with_text("When this creature enters, you may search your library for a basic Forest or Island card, put it onto the battlefield, then shuffle."),
        )
}
