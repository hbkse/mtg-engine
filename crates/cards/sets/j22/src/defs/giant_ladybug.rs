use crate::ids::GIANT_LADYBUG;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Giant Ladybug: Reach
// When this creature enters, you may search your library for a basic land card, reveal it, then shuffle and put that card on top.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GIANT_LADYBUG, "Giant Ladybug", "{2}{G}", &["Insect"], 4, 1)
        .with_keywords(&[Keyword::Reach])
        .with_ability(Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(
                ObjectFilter::basic_land_card_in_library(),
                1,
                CardDestination::TopOfLibrary,
            )),
        }).with_text("When this creature enters, you may search your library for a basic land card, reveal it, then shuffle and put that card on top."))
}
