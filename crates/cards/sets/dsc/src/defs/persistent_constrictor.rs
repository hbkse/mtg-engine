use crate::helpers::*;
use crate::ids::PERSISTENT_CONSTRICTOR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Persistent Constrictor: At the beginning of each opponent's upkeep, they lose 1 life and you put a -1/-1 counter on up to one target creature they control.
// Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PERSISTENT_CONSTRICTOR,
        "Persistent Constrictor",
        "{4}{B}",
        &["Zombie", "Snake"],
        5,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Opponent),
            vec![TargetSpec::creature().opponent_controls().optional()],
            Effect::seq(vec![
                lose(1, PlayerRef::Triggering),
                put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 1),
            ]),
        )
        .with_text("At the beginning of each opponent's upkeep, they lose 1 life and you put a -1/-1 counter on up to one target creature they control."),
    )
    .with_ability(Ability::persist())
}
