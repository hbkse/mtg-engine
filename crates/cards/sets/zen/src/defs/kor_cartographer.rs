use crate::ids::KOR_CARTOGRAPHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Kor Cartographer: When this creature enters, you may search your library for a Plains card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOR_CARTOGRAPHER,
        "Kor Cartographer",
        "{3}{W}",
        &["Kor", "Scout"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(
                ObjectFilter::card_in_library().subtype("Plains"),
                1,
                CardDestination::BattlefieldTapped,
            )),
        })
        .with_text("When this creature enters, you may search your library for a Plains card, put it onto the battlefield tapped, then shuffle."),
    )
}
