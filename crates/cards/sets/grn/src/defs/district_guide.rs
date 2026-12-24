use crate::ids::DISTRICT_GUIDE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// District Guide: When this creature enters, you may search your library for a basic land card or Gate card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DISTRICT_GUIDE,
        "District Guide",
        "{2}{G}",
        &["Elf", "Scout"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(
                ObjectFilter::card_in_library().any_of(vec![
                    ObjectFilter::basic_land_card_in_library(),
                    ObjectFilter::card_in_library().subtype("Gate"),
                ]),
                1,
                CardDestination::Hand,
            )),
        })
        .with_text("When this creature enters, you may search your library for a basic land card or Gate card, reveal it, put it into your hand, then shuffle."),
    )
}
