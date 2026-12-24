use crate::ids::SOLEMN_SIMULACRUM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Solemn Simulacrum: When this creature enters, you may search your library for a basic land card, put that card onto the battlefield tapped, then shuffle. When this creature dies, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOLEMN_SIMULACRUM,
        "Solemn Simulacrum",
        "{4}",
        &["Golem"],
        2,
        2,
    )
    .also_type(Artifact)
    .with_ability(Ability::when_enters(Effect::Optional {
        effect: Box::new(Effect::search_library(ObjectFilter::basic_land_card_in_library(), 1, CardDestination::BattlefieldTapped)),
    }).with_text("When this creature enters, you may search your library for a basic land card, put that card onto the battlefield tapped, then shuffle."))
    .with_ability(Ability::when_dies(Effect::Optional {
        effect: Box::new(Effect::draw(1)),
    }).with_text("When this creature dies, you may draw a card."))
}
