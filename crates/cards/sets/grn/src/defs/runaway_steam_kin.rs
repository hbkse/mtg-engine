use crate::helpers::*;
use crate::ids::RUNAWAY_STEAM_KIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::{Color, ManaType::Red};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Runaway Steam-Kin: Whenever you cast a red spell, if this creature has fewer than three +1/+1 counters on it, put a +1/+1 counter on this creature.
// Remove three +1/+1 counters from this creature: Add {R}{R}{R}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUNAWAY_STEAM_KIN,
        "Runaway Steam-Kin",
        "{1}{R}",
        &["Elemental"],
        1,
        1,
    )
    .with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            mtg_engine_core::ability::Trigger::you_cast(ObjectFilter::spell().color(Color::Red)),
            Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                },
                n: 3,
            })),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever you cast a red spell, if this creature has fewer than three +1/+1 counters on it, put a +1/+1 counter on this creature."),
    )
    .with_ability(Ability::mana_ability(
        vec![Cost::RemoveCounters {
            counter: CounterKind::PlusOnePlusOne,
            count: 3,
        }],
        Effect::produce(ManaProduce::Fixed(vec![Red, Red, Red])),
    ))
}
