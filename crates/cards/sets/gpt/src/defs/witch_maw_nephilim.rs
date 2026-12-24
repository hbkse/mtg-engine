use crate::ids::WITCH_MAW_NEPHILIM;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Witch-Maw Nephilim: Whenever you cast a spell, you may put two +1/+1 counters on this creature.
// Whenever this creature attacks, it gains trample until end of turn if its power is 10 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WITCH_MAW_NEPHILIM,
        "Witch-Maw Nephilim",
        "{G}{W}{U}{B}",
        &["Nephilim"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(2),
                }),
            },
        )
        .with_text("Whenever you cast a spell, you may put two +1/+1 counters on this creature."),
    )
    .with_ability(
        Ability::when_attacks(Effect::when(
            // Checked as it resolves.
            Condition::AmountAtLeast {
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
                n: 10,
            },
            Effect::gain_keyword(Objects::This, Keyword::Trample),
        ))
        .with_text("Whenever this creature attacks, it gains trample until end of turn if its power is 10 or greater."),
    )
}
