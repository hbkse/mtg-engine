use crate::helpers::*;
use crate::ids::CHOCO_SEEKER_OF_PARADISE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Choco, Seeker of Paradise: Whenever one or more Birds you control attack, look at that many cards from the top of your library. You may put one of them into your hand. Then put any number of land cards from among them onto the battlefield tapped and the rest into your graveyard.
// Landfall — Whenever a land you control enters, Choco gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHOCO_SEEKER_OF_PARADISE,
        "Choco, Seeker of Paradise",
        "{1}{G}{W}{U}",
        &["Bird"],
        3,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: once however many Birds attack.
            Trigger::OneOrMore(
                EventFilter::attacked(Who::You).object(creatures_you_control().subtype("Bird")),
            ),
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryAmount(Amount::EventAmount),
                    filter: ObjectFilter::card_in_library(),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                }.named("taken"),
                // The rest of the cards looked at: the top cards, now that
                // one (or none) has gone to hand.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryAmount(Amount::Minus(
                        Box::new(Amount::EventAmount),
                        Box::new(Amount::named("taken")),
                    )),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                    min: 0,
                    max: u32::MAX,
                    destination: CardDestination::BattlefieldTapped,
                    rest: RestDestination::Graveyard,
                    together: vec![],
                },
            ]),
        )
        .with_text("Whenever one or more Birds you control attack, look at that many cards from the top of your library. You may put one of them into your hand. Then put any number of land cards from among them onto the battlefield tapped and the rest into your graveyard."),
    )
    .with_ability(
        Ability::triggered(landfall(), vec![], Effect::pump_self(1, 0))
            .with_text("Landfall — Whenever a land you control enters, Choco gets +1/+0 until end of turn."),
    )
}
