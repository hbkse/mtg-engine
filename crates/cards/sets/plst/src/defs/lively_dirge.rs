use crate::helpers::*;
use crate::ids::LIVELY_DIRGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, Together};

// Lively Dirge: Spree (Choose one or more additional costs.)
// + {1} — Search your library for a card, put it into your graveyard, then shuffle.
// + {2} — Return up to two creature cards with total mana value 4 or less from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LIVELY_DIRGE, "Lively Dirge", "{1}{B}").spree(vec![
        (
            "{1}",
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library(),
                1,
                CardDestination::Graveyard,
            ),
        ),
        (
            "{2}",
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Graveyard,
                filter: creature_card_in_your_graveyard(),
                min: 0,
                max: 2,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![Together::TotalManaValueAtMost(Amount::Fixed(4))],
            },
        ),
    ])
}
