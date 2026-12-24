use crate::helpers::*;
use crate::ids::CORPSE_CHURN;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Corpse Churn: Mill three cards, then you may return a creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CORPSE_CHURN, "Corpse Churn", "{1}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(3),
            },
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Graveyard,
                filter: creature_card_in_your_graveyard(),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ]),
    )
}
