use crate::ids::SIBSIG_APPRAISER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Sibsig Appraiser: When this creature enters, look at the top two cards of your library. Put one of them into your hand and the other into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIBSIG_APPRAISER,
        "Sibsig Appraiser",
        "{2}{U}",
        &["Zombie", "Advisor"],
        2,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(2),
            filter: ObjectFilter::card_in_library(),
            min: 1,
            max: 1,
            destination: CardDestination::Hand,
            rest: RestDestination::Graveyard,
            together: vec![],
        })
        .with_text("When this creature enters, look at the top two cards of your library. Put one of them into your hand and the other into your graveyard."),
    )
}
