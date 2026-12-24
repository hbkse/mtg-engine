use crate::ids::AKAL_PAKAL_FIRST_AMONG_EQUALS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Akal Pakal, First Among Equals: At the beginning of each player's end step, if an artifact entered the battlefield under your control this turn, look at the top two cards of your library. Put one of them into your hand and the other into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AKAL_PAKAL_FIRST_AMONG_EQUALS,
        "Akal Pakal, First Among Equals",
        "{2}{U}",
        &["Human", "Advisor"],
        1,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            // Rule 110.2: under your control as it entered.
            Condition::happened_this_turn(
                EventFilter::enters(ObjectFilter::permanent().with_type(CardType::Artifact))
                    .by(Who::You),
            ),
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(2),
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Graveyard,
                together: vec![],
            },
        )
        .with_text("At the beginning of each player's end step, if an artifact entered the battlefield under your control this turn, look at the top two cards of your library. Put one of them into your hand and the other into your graveyard."),
    )
}
