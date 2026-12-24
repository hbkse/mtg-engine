use crate::helpers::*;
use crate::ids::UNBOUNDED_POTENTIAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Unbounded Potential: Choose one —
// • Put a +1/+1 counter on each of up to two target creatures.
// • Proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
// Entwine {3}{W} (Choose both if you pay the entwine cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNBOUNDED_POTENTIAL, "Unbounded Potential", "{1}{W}")
        .with_ability(Ability::entwine("{3}{W}"))
        .modal(vec![
            (
                vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
                put_counters(Objects::EachTarget, CounterKind::PlusOnePlusOne, 1),
            ),
            (vec![], Effect::Proliferate),
        ])
}
