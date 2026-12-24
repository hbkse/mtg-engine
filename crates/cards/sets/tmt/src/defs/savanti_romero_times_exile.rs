use crate::ids::SAVANTI_ROMERO_TIMES_EXILE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::turn::Step;

// Savanti Romero, Time's Exile: Trample
// At the beginning of combat on your turn, put a +1/+1 counter on Savanti Romero. Then you draw X cards and lose X life, where X is the number of counters on Savanti Romero.
pub fn card() -> CardDefinition {
    let x = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::TotalCounters,
    };
    CardDefinition::creature(
        SAVANTI_ROMERO_TIMES_EXILE,
        "Savanti Romero, Time's Exile",
        "{3}{B}{B}",
        &["Demon", "Wizard"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::plus_one_counters_on_self(1),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: x(),
                },
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: x(),
                },
            ]),
        )
        .with_text("At the beginning of combat on your turn, put a +1/+1 counter on Savanti Romero. Then you draw X cards and lose X life, where X is the number of counters on Savanti Romero."),
    )
}
