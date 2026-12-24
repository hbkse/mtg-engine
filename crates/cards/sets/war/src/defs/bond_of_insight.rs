use crate::helpers::*;
use crate::ids::BOND_OF_INSIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};

// Bond of Insight: Each player mills four cards. Return up to two instant and/or sorcery cards from your graveyard to your hand. Exile Bond of Insight.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BOND_OF_INSIGHT, "Bond of Insight", "{3}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::EachPlayer,
                count: Amount::Fixed(4),
            },
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Graveyard,
                filter: instant_or_sorcery_in_your_graveyard(),
                min: 0,
                max: 2,
                destination: CardDestination::Hand,
                rest: RestDestination::Stay,
                together: vec![],
            },
            Effect::exile(Objects::This),
        ]),
    )
}
