use crate::ids::DISCORDANT_SPIRIT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::turn::Step;

// Discordant Spirit: At the beginning of each end step, if it's an opponent's turn, put a +1/+1 counter on this creature for each 1 damage dealt to you this turn.
// At the beginning of your end step, remove all +1/+1 counters from this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DISCORDANT_SPIRIT,
        "Discordant Spirit",
        "{2}{B}{R}",
        &["Spirit"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            Condition::Not(Box::new(Condition::YourTurn)),
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::SumEvents {
                    event: EventFilter::player_dealt_damage(Who::You, None),
                    window: Window::ThisTurn,
                },
            },
        )
        .with_text("At the beginning of each end step, if it's an opponent's turn, put a +1/+1 counter on this creature for each 1 damage dealt to you this turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::RemoveCounters {
                from: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                },
            },
        )
        .with_text("At the beginning of your end step, remove all +1/+1 counters from this creature."),
    )
}
