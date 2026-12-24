use crate::ids::MYR_KINSMITH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Myr Kinsmith: When this creature enters, you may search your library for a Myr card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MYR_KINSMITH, "Myr Kinsmith", "{4}", &["Myr"], 3, 1)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::when_enters(Effect::Optional {
                effect: Box::new(Effect::search_library(
                    ObjectFilter::card_in_library().subtype("Myr"),
                    1,
                    CardDestination::Hand,
                )),
            })
            .with_text("When this creature enters, you may search your library for a Myr card, reveal it, put it into your hand, then shuffle."),
        )
}
