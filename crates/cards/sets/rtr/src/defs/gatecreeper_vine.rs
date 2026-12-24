use crate::ids::GATECREEPER_VINE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Gatecreeper Vine: Defender
// When this creature enters, you may search your library for a basic land card or a Gate card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GATECREEPER_VINE,
        "Gatecreeper Vine",
        "{1}{G}",
        &["Plant"],
        0,
        2,
    )
    .with_keywords(&[Keyword::Defender])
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
        .with_text("When this creature enters, you may search your library for a basic land card or a Gate card, reveal it, put it into your hand, then shuffle."),
    )
}
