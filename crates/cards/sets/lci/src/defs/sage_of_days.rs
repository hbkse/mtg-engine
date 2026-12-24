use crate::ids::SAGE_OF_DAYS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Sage of Days: When this creature enters, look at the top three cards of your library. You may put one of those cards back on top of your library. Put the rest into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAGE_OF_DAYS,
        "Sage of Days",
        "{2}{U}",
        &["Human", "Wizard"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(3),
            filter: ObjectFilter::card_in_library(),
            min: 0,
            max: 1,
            destination: CardDestination::TopOfLibrary,
            rest: RestDestination::Graveyard,
            together: vec![],
        })
        .with_text("When this creature enters, look at the top three cards of your library. You may put one of those cards back on top of your library. Put the rest into your graveyard."),
    )
}
