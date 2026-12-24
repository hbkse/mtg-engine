use crate::ids::PROCTORS_GAZE;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Proctor's Gaze: Return up to one target nonland permanent to its owner's hand. Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PROCTORS_GAZE, "Proctor's Gaze", "{2}{G}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().not_type(Land)).optional()],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::Search {
                shuffle: true,
                filter: ObjectFilter::basic_land_card_in_library(),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::BattlefieldTapped,
            },
        ]),
    )
}
