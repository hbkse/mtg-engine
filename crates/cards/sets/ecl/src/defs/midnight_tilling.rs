use crate::helpers::*;
use crate::ids::MIDNIGHT_TILLING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::FilterZone;

// Midnight Tilling: Mill four cards, then you may return a permanent card from among them to your hand. (To mill four cards, put the top four cards of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(MIDNIGHT_TILLING, "Midnight Tilling", "{1}{G}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 701.17a: mill.
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(4),
            }
            .named("milled"),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Those(Objects::named("milled")),
                filter: permanent_card(FilterZone::Any),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ]),
    )
}
