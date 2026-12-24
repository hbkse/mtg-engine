use crate::helpers::*;
use crate::ids::UNDER_THE_SKIN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::FilterZone;

// Under the Skin: Manifest dread. (Look at the top two cards of your library. Put one onto the battlefield face down as a 2/2 creature and the other into your graveyard. Turn it face up any time for its mana cost if it's a creature card.)
// You may return a permanent card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(UNDER_THE_SKIN, "Under the Skin", "{2}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::manifest_dread(),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Graveyard,
                filter: permanent_card(FilterZone::Graveyard),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ]),
    )
}
