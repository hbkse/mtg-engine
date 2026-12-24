use crate::ids::FORTUNES_FAVOR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Fortune's Favor: Target opponent looks at the top four cards of your library and separates them into a face-down pile and a face-up pile. Put one pile into your hand and the other into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FORTUNES_FAVOR, "Fortune's Favor", "{3}{U}").spell(
        vec![TargetSpec::opponent()],
        Effect::ChosenBy {
            chooser: PlayerRef::Target(0),
            effect: Box::new(
                Effect::separate_piles(
                    CardSource::TopOfLibrary(4),
                    PlayerRef::Controller,
                    CardDestination::Hand,
                    CardDestination::Graveyard,
                )
                .face_down_pile(),
            ),
        },
    )
}
