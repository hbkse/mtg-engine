use crate::helpers::*;
use crate::ids::FEAST_ON_THE_FALLEN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Feast on the Fallen: At the beginning of each upkeep, if an opponent lost life last turn, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FEAST_ON_THE_FALLEN, "Feast on the Fallen", "{2}{B}")
        .with_ability(
            // Rule 603.4: an intervening "if".
            Ability::triggered_if(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                Condition::Happened {
                    event: EventFilter::life_lost(Who::Opponent),
                    window: Window::LastTurn,
                },
                vec![TargetSpec::creature().you_control()],
                plus_counter(0),
            )
            .with_text("At the beginning of each upkeep, if an opponent lost life last turn, put a +1/+1 counter on target creature you control."),
        )
}
