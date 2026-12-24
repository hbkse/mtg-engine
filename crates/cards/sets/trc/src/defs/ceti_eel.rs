use crate::helpers::*;
use crate::ids::CETI_EEL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Ceti Eel: When this creature enters, mill two cards, then put a +1/+1 counter on this creature for each artifact and/or creature card in your graveyard. (To mill two cards, put the top two cards of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(CETI_EEL, "Ceti Eel", "{3}{B}", &["Worm"], 2, 2).with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(2),
            },
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                // An artifact creature card counts once.
                count: count(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .any_type(&[CardType::Artifact, CardType::Creature]),
                ),
            },
        ]))
        .with_text("When this creature enters, mill two cards, then put a +1/+1 counter on this creature for each artifact and/or creature card in your graveyard."),
    )
}
