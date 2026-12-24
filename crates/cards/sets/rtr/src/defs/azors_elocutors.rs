use crate::helpers::*;
use crate::ids::AZORS_ELOCUTORS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::event::EventFilter;

// Azor's Elocutors: At the beginning of your upkeep, put a filibuster counter on this creature. Then if this creature has five or more filibuster counters on it, you win the game.
// Whenever a source deals damage to you, remove a filibuster counter from this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AZORS_ELOCUTORS,
        "Azor's Elocutors",
        "{3}{W/U}{W/U}",
        &["Human", "Advisor"],
        3,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::This,
                    counter: named("filibuster"),
                    count: Amount::Fixed(1),
                },
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(named("filibuster")),
                        },
                        n: 5,
                    },
                    Effect::win_the_game(),
                ),
            ]),
        )
        .with_text("At the beginning of your upkeep, put a filibuster counter on this creature. Then if this creature has five or more filibuster counters on it, you win the game."),
    )
    .with_ability(
        // Each source's damage is its own event (rule 120.2): one trigger
        // per source.
        Ability::triggered(
            Trigger::On(EventFilter::player_dealt_damage(Who::You, None)),
            vec![],
            Effect::RemoveCounters {
                from: Objects::This,
                counter: named("filibuster"),
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever a source deals damage to you, remove a filibuster counter from this creature."),
    )
}
