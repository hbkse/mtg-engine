use crate::ids::RANSACK_THE_LAB;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ransack the Lab: Look at the top three cards of your library. Put one of them into your hand and the rest into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RANSACK_THE_LAB, "Ransack the Lab", "{1}{B}").spell(
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(3),
            filter: ObjectFilter::card_in_library(),
            min: 1,
            max: 1,
            destination: CardDestination::Hand,
            rest: RestDestination::Graveyard,
            together: vec![],
        },
    )
}
