use crate::ids::SCAMPERING_SURVEYOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Scampering Surveyor: When this creature enters, search your library for a basic land card or Cave card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCAMPERING_SURVEYOR,
        "Scampering Surveyor",
        "{4}",
        &["Gnome"],
        3,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_enters(Effect::search_library(
            ObjectFilter::card_in_library().any_of(vec![
                ObjectFilter::basic_land_card_in_library(),
                ObjectFilter::card_in_library().subtype("Cave"),
            ]),
            1,
            CardDestination::BattlefieldTapped,
        ))
        .with_text("When this creature enters, search your library for a basic land card or Cave card, put it onto the battlefield tapped, then shuffle."),
    )
}
