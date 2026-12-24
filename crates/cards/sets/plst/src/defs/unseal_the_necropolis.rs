use crate::ids::UNSEAL_THE_NECROPOLIS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Unseal the Necropolis: Each player mills three cards. Then you return up to two creature cards from your graveyard to your hand. (To mill three cards, a player puts the top three cards of their library into their graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNSEAL_THE_NECROPOLIS, "Unseal the Necropolis", "{2}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::EachPlayer,
                count: Amount::Fixed(3),
            },
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Graveyard,
                filter: ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .you_control(),
                min: 0,
                max: 2,
                destination: CardDestination::Hand,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ]),
    )
}
