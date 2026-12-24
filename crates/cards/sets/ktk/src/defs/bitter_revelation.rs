use crate::helpers::*;
use crate::ids::BITTER_REVELATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Bitter Revelation: Look at the top four cards of your library. Put two of them into your hand and the rest into your graveyard. You lose 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BITTER_REVELATION, "Bitter Revelation", "{3}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(4),
                filter: ObjectFilter::card_in_library(),
                min: 2,
                max: 2,
                destination: CardDestination::Hand,
                rest: RestDestination::Graveyard,
                together: vec![],
            },
            lose(2, PlayerRef::Controller),
        ]),
    )
}
