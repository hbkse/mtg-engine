use crate::ids::RIDDLES_IN_THE_DARK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef};

// Riddles in the Dark: Look at the top four cards of your library and separate them into a face-down pile and a face-up pile. An opponent chooses one of the piles. Put that pile into your hand and the other into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RIDDLES_IN_THE_DARK, "Riddles in the Dark", "{2}{U}").spell(
        vec![],
        Effect::separate_piles(
            CardSource::TopOfLibrary(4),
            PlayerRef::EachOpponent,
            CardDestination::Hand,
            CardDestination::Graveyard,
        )
        .face_down_pile(),
    )
}
