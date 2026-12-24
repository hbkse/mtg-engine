use crate::helpers::*;
use crate::ids::ACOLYTE_OF_AFFLICTION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::FilterZone;

// Acolyte of Affliction: When this creature enters, mill two cards, then you may return a permanent card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ACOLYTE_OF_AFFLICTION,
        "Acolyte of Affliction",
        "{2}{B}{G}",
        &["Human", "Cleric"],
        2,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(2),
            },
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Graveyard,
                filter: permanent_card(FilterZone::Graveyard).you_own(),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ]))
        .with_text("When this creature enters, mill two cards, then you may return a permanent card from your graveyard to your hand."),
    )
}
