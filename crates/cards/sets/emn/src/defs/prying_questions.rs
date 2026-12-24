use crate::helpers::*;
use crate::ids::PRYING_QUESTIONS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Prying Questions: Target opponent loses 3 life and puts a card from their hand on top of their library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PRYING_QUESTIONS, "Prying Questions", "{2}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            lose(3, PlayerRef::Target(0)),
            Effect::ChooseCards {
                chooser: PlayerRef::Target(0),
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand(),
                min: 1,
                max: 1,
                destination: CardDestination::TopOfLibrary,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ]),
    )
}
