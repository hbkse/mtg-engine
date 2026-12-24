use crate::ids::SHRINE_STEWARD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Shrine Steward: When this creature enters, you may search your library for an Aura or Shrine card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHRINE_STEWARD, "Shrine Steward", "{5}", &["Construct"], 3, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::when_enters(Effect::Optional {
                effect: Box::new(Effect::search_library(
                    ObjectFilter::card_in_library()
                        .subtype("Aura")
                        .subtype("Shrine"),
                    1,
                    CardDestination::Hand,
                )),
            })
            .with_text("When this creature enters, you may search your library for an Aura or Shrine card, reveal it, put it into your hand, then shuffle."),
        )
}
