use crate::helpers::*;
use crate::ids::ANOTHER_CHANCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};

// Another Chance: You may mill two cards. Then return up to two creature cards from your graveyard to your hand. (To mill two cards, put the top two cards of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ANOTHER_CHANCE, "Another Chance", "{2}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Optional {
                effect: Box::new(Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(2),
                }),
            },
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Graveyard,
                filter: creature_card_in_your_graveyard(),
                min: 0,
                max: 2,
                destination: CardDestination::Hand,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ]),
    )
}
