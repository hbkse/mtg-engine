use crate::helpers::*;
use crate::ids::MALEVOLENT_RUMBLE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::FilterZone;

// Malevolent Rumble: Reveal the top four cards of your library. You may put a permanent card from among them into your hand. Put the rest into your graveyard. Create a 0/1 colorless Eldrazi Spawn creature token with "Sacrifice this token: Add {C}."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MALEVOLENT_RUMBLE, "Malevolent Rumble", "{1}{G}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 701.20a: the cards are revealed.
            Effect::reveal_top(Amount::Fixed(4)),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(4),
                filter: permanent_card(FilterZone::Library),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Graveyard,
                together: vec![],
            },
            Effect::create_tokens(token("mh3", token_ids::ELDRAZI_SPAWN), 1),
        ]),
    )
}
