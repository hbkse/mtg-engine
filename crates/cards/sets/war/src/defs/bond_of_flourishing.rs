use crate::helpers::*;
use crate::ids::BOND_OF_FLOURISHING;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Bond of Flourishing: Look at the top three cards of your library. You may reveal a permanent card from among them and put it into your hand. Put the rest on the bottom of your library in any order. You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BOND_OF_FLOURISHING, "Bond of Flourishing", "{1}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(3),
                filter: ObjectFilter::card_in_library().any_type(&CardType::PERMANENT_TYPES),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryAnyOrder,
                together: vec![],
            },
            Effect::gain_life(3),
        ]),
    )
}
