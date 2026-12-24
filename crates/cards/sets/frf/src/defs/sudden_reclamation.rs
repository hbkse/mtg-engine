use crate::ids::SUDDEN_RECLAMATION;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sudden Reclamation: Mill four cards, then return a creature card and a land card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    let return_one = |t: CardType| Effect::ChooseCards {
        chooser: PlayerRef::Controller,
        from: CardSource::GraveyardOf(PlayerRef::Controller),
        filter: ObjectFilter::card_in_graveyard().with_type(t),
        min: 1,
        max: 1,
        destination: CardDestination::Hand,
        rest: RestDestination::Stay,
        together: vec![],
    };
    CardDefinition::instant(SUDDEN_RECLAMATION, "Sudden Reclamation", "{3}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(4),
            },
            return_one(CardType::Creature),
            return_one(CardType::Land),
        ]),
    )
}
