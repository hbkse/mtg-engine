use crate::helpers::*;
use crate::ids::DRACONIC_MURALISTS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Draconic Muralists: When this creature dies, you may search your library for a Dragon card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DRACONIC_MURALISTS, "Draconic Muralists", "{3}{G}", &["Dragon", "Bard"], 4, 3)
        .with_ability(
            Ability::when_dies(Effect::Optional {
                effect: Box::new(Effect::search_library(
                    ObjectFilter::card_in_library().subtype("Dragon"),
                    1,
                    CardDestination::Hand,
                )),
            })
            .with_text("When this creature dies, you may search your library for a Dragon card, reveal it, put it into your hand, then shuffle."),
        )
}
