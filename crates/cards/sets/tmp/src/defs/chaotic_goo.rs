use crate::helpers::*;
use crate::ids::CHAOTIC_GOO;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Chaotic Goo: This creature enters with three +1/+1 counters on it.
// At the beginning of your upkeep, you may flip a coin. If you win the flip, put a +1/+1 counter on this creature. If you lose the flip, remove a +1/+1 counter from this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHAOTIC_GOO, "Chaotic Goo", "{2}{R}{R}", &["Ooze"], 0, 0)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(3),
            condition: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::flip_coin(
                        Some(Effect::plus_one_counters_on_self(1)),
                        Some(Effect::RemoveCounters {
                            from: Objects::This,
                            counter: CounterKind::PlusOnePlusOne,
                            count: Amount::Fixed(1),
                        }),
                    )),
                },
            )
            .with_text("At the beginning of your upkeep, you may flip a coin. If you win the flip, put a +1/+1 counter on this creature. If you lose the flip, remove a +1/+1 counter from this creature."),
        )
}
