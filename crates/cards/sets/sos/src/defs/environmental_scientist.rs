use crate::helpers::*;
use crate::ids::ENVIRONMENTAL_SCIENTIST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};

// Environmental Scientist: When this creature enters, you may search your library for a basic land card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ENVIRONMENTAL_SCIENTIST, "Environmental Scientist", "{1}{G}", &["Human", "Druid"], 2, 2)
        .with_ability(
            Ability::when_enters(Effect::Optional {
                effect: Box::new(search_basic_lands(1, CardDestination::Hand)),
            })
            .with_text("When this creature enters, you may search your library for a basic land card, reveal it, put it into your hand, then shuffle."),
        )
}
