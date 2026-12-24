use crate::ids::HOARDING_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CardDestination, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Hoarding Dragon: Flying. When this creature enters, you may search your library for an artifact card, exile it, then shuffle. When this creature dies, you may put the exiled card into its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOARDING_DRAGON,
        "Hoarding Dragon",
        "{3}{R}{R}",
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::when_enters(Effect::Optional {
        effect: Box::new(Effect::search_library(ObjectFilter::card_in_library().with_type(Artifact), 1, CardDestination::ExileWithSource)),
    }).with_text("When this creature enters, you may search your library for an artifact card, exile it, then shuffle."))
    .with_ability(Ability::when_dies(Effect::Optional {
        effect: Box::new(Effect::ReturnToHand(Objects::ExiledWithThis)),
    }).with_text("When this creature dies, you may put the exiled card into its owner's hand."))
}
