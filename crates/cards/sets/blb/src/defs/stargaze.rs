use crate::ids::STARGAZE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, Together};

// Stargaze: Look at twice X cards from the top of your library. Put X cards from among them into your hand and the rest into your graveyard. You lose X life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STARGAZE, "Stargaze", "{X}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            // Rules 107.3, 608.2h: exactly X (all of them if fewer).
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibraryAmount(Amount::Scaled(Box::new(Amount::X), 2)),
                filter: ObjectFilter::card_in_library(),
                min: u32::MAX,
                max: u32::MAX,
                destination: CardDestination::Hand,
                rest: RestDestination::Graveyard,
                together: vec![Together::AtMost(Amount::X)],
            },
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            },
        ]),
    )
}
