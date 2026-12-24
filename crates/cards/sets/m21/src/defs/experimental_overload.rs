use crate::helpers::*;
use crate::ids::EXPERIMENTAL_OVERLOAD;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};

// Experimental Overload: Create an X/X blue and red Weird creature token, where X is the number of instant and sorcery cards in your graveyard. Then you may return an instant or sorcery card from your graveyard to your hand. Exile Experimental Overload.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXPERIMENTAL_OVERLOAD, "Experimental Overload", "{2}{U}{R}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 111.4: the effect sets the token's size.
            Effect::sized_tokens(
                token("m21", token_ids::WEIRD),
                Amount::Fixed(1),
                count(instant_or_sorcery_in_your_graveyard()),
            ),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Graveyard,
                filter: instant_or_sorcery_in_your_graveyard(),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Stay,
                together: vec![],
            },
            Effect::exile(Objects::This),
        ]),
    )
}
