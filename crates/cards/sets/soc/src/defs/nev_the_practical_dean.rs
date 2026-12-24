use crate::helpers::*;
use crate::ids::NEV_THE_PRACTICAL_DEAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Nev, the Practical Dean: Creatures you control with counters on them have trample.
// Whenever you cast your first spell with {X} in its mana cost each turn, put X +1/+1 counters on Nev.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEV_THE_PRACTICAL_DEAN,
        "Nev, the Practical Dean",
        "{2}{G}",
        &["Merfolk", "Wizard"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::grant(
        creatures_you_control().with_any_counter(),
        Keyword::Trample,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell().x_in_mana_cost(), 1),
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::ValueOfX,
                },
            },
        )
        .with_text("Whenever you cast your first spell with {X} in its mana cost each turn, put X +1/+1 counters on Nev."),
    )
}
