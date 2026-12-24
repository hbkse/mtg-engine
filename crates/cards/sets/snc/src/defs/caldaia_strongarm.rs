use crate::ids::CALDAIA_STRONGARM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Caldaia Strongarm: When this creature enters, put two +1/+1 counters on target creature.
// Blitz {3}{G} (If you cast this spell for its blitz cost, it gains haste and "When this creature dies, draw a card." Sacrifice it at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CALDAIA_STRONGARM,
        "Caldaia Strongarm",
        "{4}{G}",
        &["Human", "Warrior"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(2),
            },
        )
        .with_text("When this creature enters, put two +1/+1 counters on target creature."),
    )
    .blitz("{3}{G}")
}
