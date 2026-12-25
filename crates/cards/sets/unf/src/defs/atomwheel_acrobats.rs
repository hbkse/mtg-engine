use crate::helpers::*;
use crate::ids::ATOMWHEEL_ACROBATS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::EventPredicate;
use mtg_engine_core::object::CounterKind;

// Atomwheel Acrobats: Whenever you roll a 1 or 2, put that many +1/+1 counters on this creature.
// {2}{G}: Roll a six-sided die.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ATOMWHEEL_ACROBATS,
        "Atomwheel Acrobats",
        "{3}{G}",
        &["Elf", "Performer"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::rolls_a_die(
                Who::You,
                vec![
                    EventPredicate::AmountAtLeast(1),
                    EventPredicate::AmountAtMost(2),
                ],
            ),
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::EventAmount,
            },
        )
        .with_text("Whenever you roll a 1 or 2, put that many +1/+1 counters on this creature."),
    )
    .with_ability(
        Ability::activated(vec![mana("{2}{G}")], vec![], Effect::roll_die(6, vec![]))
            .with_text("{2}{G}: Roll a six-sided die."),
    )
}
