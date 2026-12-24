use crate::ids::ADDLE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Addle: Choose a color. Target player reveals their hand and you choose a card of that color from it. That player discards that card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ADDLE, "Addle", "{1}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::ChooseColor,
            Effect::Reveal(Objects::Matching(
                ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0)),
            )),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand().chosen_color(),
                min: 1,
                max: 1,
                destination: CardDestination::Graveyard,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ]),
    )
}
