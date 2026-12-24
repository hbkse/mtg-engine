use crate::helpers::*;
use crate::ids::PULSAR_SQUADRON_ACE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Pulsar Squadron Ace: When this creature enters, look at the top five cards of your library. You may reveal a Spacecraft card from among them and put it into your hand. Put the rest on the bottom of your library in a random order. If you didn't put a card into your hand this way, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PULSAR_SQUADRON_ACE,
        "Pulsar Squadron Ace",
        "{1}{W}",
        &["Human", "Pilot"],
        1,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(5),
                filter: ObjectFilter::card_in_library().subtype("Spacecraft"),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            }.named("taken"),
            Effect::when(
                Condition::AmountEquals {
                    amount: Amount::named("taken"),
                    n: 0,
                },
                plus_one_counter(Objects::This),
            ),
        ]))
        .with_text("When this creature enters, look at the top five cards of your library. You may reveal a Spacecraft card from among them and put it into your hand. Put the rest on the bottom of your library in a random order. If you didn't put a card into your hand this way, put a +1/+1 counter on this creature."),
    )
}
