use crate::helpers::*;
use crate::ids::LASTING_TARFIRE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Lasting Tarfire: At the beginning of each end step, if you put a counter on a creature this turn, this enchantment deals 2 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LASTING_TARFIRE, "Lasting Tarfire", "{1}{R}").with_ability(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            Condition::happened_this_turn(
                EventFilter::new(EventKind::CountersPut)
                    .object(ObjectFilter::creature())
                    .by(Who::You),
            ),
            vec![],
            damage_each_opponent(2),
        )
        .with_text("At the beginning of each end step, if you put a counter on a creature this turn, this enchantment deals 2 damage to each opponent."),
    )
}
