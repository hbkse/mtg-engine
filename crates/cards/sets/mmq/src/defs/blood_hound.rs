use crate::ids::BLOOD_HOUND;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;

// Blood Hound: Whenever you're dealt damage, you may put that many +1/+1 counters on this creature.
// At the beginning of your end step, remove all +1/+1 counters from this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLOOD_HOUND, "Blood Hound", "{2}{R}", &["Dog"], 1, 1)
        .with_ability(
            // Rule 603.2c: once for all the damage dealt at the same time.
            Ability::triggered(
                Trigger::player_dealt_damage(Who::You, None),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::PutCounters {
                        on: Objects::This,
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::EventAmount,
                    }),
                },
            )
            .with_text("Whenever you're dealt damage, you may put that many +1/+1 counters on this creature."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::RemoveCounters {
                    from: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                    },
                },
            )
            .with_text("At the beginning of your end step, remove all +1/+1 counters from this creature."),
        )
}
