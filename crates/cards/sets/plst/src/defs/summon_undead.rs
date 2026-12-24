use crate::helpers::*;
use crate::ids::SUMMON_UNDEAD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};

// Summon Undead: You may mill three cards. Then return a creature card from your graveyard to the battlefield. (To mill a card, put the top card of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SUMMON_UNDEAD, "Summon Undead", "{4}{B}").spell(
        vec![],
        Effect::seq(vec![
            may(Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(3),
            }),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Graveyard,
                filter: creature_card_in_your_graveyard(),
                min: 1,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ]),
    )
}
