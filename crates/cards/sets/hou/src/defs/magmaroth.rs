use crate::helpers::*;
use crate::ids::MAGMAROTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::turn::Step;

// Magmaroth: At the beginning of your upkeep, put a -1/-1 counter on this creature.
// Whenever you cast a noncreature spell, remove a -1/-1 counter from this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MAGMAROTH, "Magmaroth", "{3}{R}", &["Elemental"], 5, 5)
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::You),
                vec![],
                put_counters(Objects::This, CounterKind::MinusOneMinusOne, 1),
            )
            .with_text("At the beginning of your upkeep, put a -1/-1 counter on this creature."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, noncreature_spell()),
                vec![],
                Effect::RemoveCounters {
                    from: Objects::This,
                    counter: CounterKind::MinusOneMinusOne,
                    count: Amount::Fixed(1),
                },
            )
            .with_text(
                "Whenever you cast a noncreature spell, remove a -1/-1 counter from this creature.",
            ),
        )
}
