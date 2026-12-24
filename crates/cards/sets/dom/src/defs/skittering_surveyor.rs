use crate::helpers::*;
use crate::ids::SKITTERING_SURVEYOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};

// Skittering Surveyor: When this creature enters, you may search your library for a basic land card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKITTERING_SURVEYOR,
        "Skittering Surveyor",
        "{3}",
        &["Construct"],
        1,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(search_basic_lands(1, CardDestination::Hand)),
        })
        .with_text("When this creature enters, you may search your library for a basic land card, reveal it, put it into your hand, then shuffle."),
    )
}
