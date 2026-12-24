use crate::helpers::*;
use crate::ids::DEATHBRINGER_THOCTAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Deathbringer Thoctar: Whenever another creature dies, you may put a +1/+1 counter on this creature.
// Remove a +1/+1 counter from this creature: It deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEATHBRINGER_THOCTAR,
        "Deathbringer Thoctar",
        "{4}{B}{R}",
        &["Zombie", "Beast"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().other()),
            vec![],
            Effect::Optional {
                effect: Box::new(put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1)),
            },
        )
        .with_text("Whenever another creature dies, you may put a +1/+1 counter on this creature."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::RemoveCounters {
                counter: CounterKind::PlusOnePlusOne,
                count: 1,
            }],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("Remove a +1/+1 counter from this creature: It deals 1 damage to any target."),
    )
}
