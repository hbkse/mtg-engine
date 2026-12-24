use crate::ids::SILVERGLADE_ELEMENTAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Silverglade Elemental: When this creature enters, you may search your library for a Forest card, put that card onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SILVERGLADE_ELEMENTAL, "Silverglade Elemental", "{4}{G}", &["Elemental"], 4, 4)
        .with_ability(
            Ability::when_enters(Effect::Optional {
                effect: Box::new(Effect::search_library(
                    ObjectFilter::card_in_library().subtype("Forest"),
                    1,
                    CardDestination::Battlefield,
                )),
            })
            .with_text("When this creature enters, you may search your library for a Forest card, put that card onto the battlefield, then shuffle."),
        )
}
