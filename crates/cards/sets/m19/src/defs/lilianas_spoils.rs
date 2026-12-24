use crate::helpers::*;
use crate::ids::LILIANAS_SPOILS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Liliana's Spoils: Target opponent discards a card.
// Look at the top five cards of your library. You may reveal a black card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LILIANAS_SPOILS, "Liliana's Spoils", "{3}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            discard_for(1, PlayerRef::Target(0)),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(5),
                filter: ObjectFilter::card_in_library().color(Color::Black),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        ]),
    )
}
