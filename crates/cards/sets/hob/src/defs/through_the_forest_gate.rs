use crate::ids::THROUGH_THE_FOREST_GATE;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Through the Forest Gate: Look at the top twenty cards of your library, put any number of land cards from among them onto the battlefield tapped, then shuffle. You gain 8 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        THROUGH_THE_FOREST_GATE,
        "Through the Forest Gate",
        "{6}{G}{G}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(20),
                filter: ObjectFilter::card_in_library().with_type(Land),
                min: 0,
                max: 20,
                destination: CardDestination::BattlefieldTapped,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            },
            Effect::gain_life(8),
        ]),
    )
}
