use crate::ids::INGENIOUS_PRODIGY;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Ingenious Prodigy: Skulk (This creature can't be blocked by creatures with greater power.)
// This creature enters with X +1/+1 counters on it.
// At the beginning of your upkeep, if this creature has one or more +1/+1 counters on it, you may remove a +1/+1 counter from it. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INGENIOUS_PRODIGY,
        "Ingenious Prodigy",
        "{X}{U}",
        &["Human", "Wizard"],
        0,
        1,
    )
    .with_ability(Ability::skulk())
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::X,
        condition: None,
    }))
    .with_ability(
        // Rule 603.4: an intervening "if", checked again as it resolves.
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::AmountAtLeast {
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: mtg_engine_core::effect::Quantity::Counters(CounterKind::PlusOnePlusOne),
                },
                n: 1,
            },
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::RemoveCounters {
                        from: Objects::This,
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(1),
                    }.named("counters"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("counters"),
                            n: 1,
                        },
                        Effect::draw(1),
                    ),
                ])),
            },
        )
        .with_text("At the beginning of your upkeep, if this creature has one or more +1/+1 counters on it, you may remove a +1/+1 counter from it. If you do, draw a card."),
    )
}
