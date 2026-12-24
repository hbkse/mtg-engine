use crate::helpers::*;
use crate::ids::IRIDESCENT_HORNBEETLE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Iridescent Hornbeetle: At the beginning of your end step, create a 1/1 green Insect creature token for each +1/+1 counter you've put on creatures under your control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRIDESCENT_HORNBEETLE,
        "Iridescent Hornbeetle",
        "{4}{G}",
        &["Insect"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(mtg_engine_core::turn::Step::End, Who::You),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("znr", token_ids::INSECT_1_1_GREEN),
                Amount::SumEvents {
                    event: EventFilter::new(EventKind::CountersPut)
                        .by(Who::You)
                        .object(ObjectFilter::creature())
                        .with(EventPredicate::Counter(CounterKind::PlusOnePlusOne))
                        .with(EventPredicate::ControlledThen(Who::You)),
                    window: Window::ThisTurn,
                },
            ),
        )
        .with_text("At the beginning of your end step, create a 1/1 green Insect creature token for each +1/+1 counter you've put on creatures under your control this turn."),
    )
}
