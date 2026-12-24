use crate::helpers::*;
use crate::ids::DRUIDIC_RITUAL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, Together};

// Druidic Ritual: You may mill three cards. Then return up to one creature card and up to one land card from your graveyard to your hand. (To mill a card, put the top card of your library into your graveyard.)
pub fn card() -> CardDefinition {
    let card = |t: CardType| ObjectFilter::card_in_graveyard().with_type(t);
    CardDefinition::sorcery(DRUIDIC_RITUAL, "Druidic Ritual", "{2}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Optional {
                effect: Box::new(Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                }),
            },
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Graveyard,
                filter: ObjectFilter::card_in_graveyard()
                    .any_type(&[CardType::Creature, CardType::Land]),
                min: 0,
                max: 2,
                destination: CardDestination::Hand,
                rest: RestDestination::Stay,
                together: vec![Together::EachMatchesADifferent(vec![
                    card(CardType::Creature),
                    card(CardType::Land),
                ])],
            },
        ]),
    )
}
