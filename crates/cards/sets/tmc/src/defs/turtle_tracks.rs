use crate::helpers::*;
use crate::ids::TURTLE_TRACKS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Turtle Tracks: Any number of target players may each search their library for a basic land card, put it onto the battlefield under their control, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TURTLE_TRACKS, "Turtle Tracks", "{2}{G}").spell(
        vec![TargetSpec::player().any_number()],
        Effect::ForEachPlayer {
            players: PlayerRef::EachTargetPlayer,
            effect: Box::new(Effect::Optional {
                effect: Box::new(Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::basic_land_card_in_library(),
                    max: Amount::Fixed(1),
                    together: vec![],
                    destination: CardDestination::Battlefield,
                }),
            }),
        },
    )
}
