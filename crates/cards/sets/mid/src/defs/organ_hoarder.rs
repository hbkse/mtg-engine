use crate::ids::ORGAN_HOARDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Organ Hoarder: When this creature enters, look at the top three cards of your library, then put one of them into your hand and the rest into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ORGAN_HOARDER, "Organ Hoarder", "{3}{U}", &["Zombie"], 3, 2).with_ability(
        Ability::when_enters(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(3),
            filter: ObjectFilter::card_in_library(),
            min: 1,
            max: 1,
            destination: CardDestination::Hand,
            rest: RestDestination::Graveyard,
            together: vec![],
        })
        .with_text("When this creature enters, look at the top three cards of your library, then put one of them into your hand and the rest into your graveyard."),
    )
}
