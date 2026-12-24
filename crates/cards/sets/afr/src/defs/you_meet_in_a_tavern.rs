use crate::helpers::*;
use crate::ids::YOU_MEET_IN_A_TAVERN;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// You Meet in a Tavern: Choose one —
// • Form a Party — Look at the top five cards of your library. You may reveal any number of creature cards from among them and put them into your hand. Put the rest on the bottom of your library in a random order.
// • Start a Brawl — Creatures you control get +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(YOU_MEET_IN_A_TAVERN, "You Meet in a Tavern", "{2}{G}{G}").modal(vec![
        (
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(5),
                filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                min: 0,
                max: 5,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        ),
        (
            vec![],
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
        ),
    ])
}
