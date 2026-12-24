use crate::helpers::*;
use crate::ids::ZIMONE_INFINITE_ANALYST;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Zimone, Infinite Analyst: The first spell you cast with {X} in its mana cost each turn costs {1} less to cast for each +1/+1 counter on Zimone.
// Whenever you cast your first spell with {X} in its mana cost each turn, put two +1/+1 counters on Zimone.
pub fn card() -> CardDefinition {
    let x_spell = || ObjectFilter::spell().x_in_mana_cost();
    CardDefinition::creature(
        ZIMONE_INFINITE_ANALYST,
        "Zimone, Infinite Analyst",
        "{1}{G}{U}",
        &["Human", "Wizard"],
        0,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::CostReductionBy {
        spells: x_spell().nth_among_spells_this_turn(1, x_spell()),
        amount: Amount::Quantity {
            of: Objects::This,
            what: Quantity::Counters(CounterKind::PlusOnePlusOne),
        },
    }))
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, x_spell(), 1),
            vec![],
            put_counters(Objects::This, CounterKind::PlusOnePlusOne, 2),
        )
        .with_text("Whenever you cast your first spell with {X} in its mana cost each turn, put two +1/+1 counters on Zimone."),
    )
}
