use crate::helpers::*;
use crate::ids::RENEGADE_KRASIS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;

// Renegade Krasis: Evolve
// Whenever this creature evolves, put a +1/+1 counter on each other creature you control with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RENEGADE_KRASIS,
        "Renegade Krasis",
        "{1}{G}{G}",
        &["Beast", "Mutant"],
        3,
        2,
    )
    .with_ability(Ability::evolve())
    .with_ability(
        Ability::triggered(
            Trigger::evolves(),
            vec![],
            put_counters(
                Objects::Matching(
                    creatures_you_control()
                        .other()
                        .with_counter(CounterKind::PlusOnePlusOne),
                ),
                CounterKind::PlusOnePlusOne,
                1,
            ),
        )
        .with_text("Whenever this creature evolves, put a +1/+1 counter on each other creature you control with a +1/+1 counter on it."),
    )
}
