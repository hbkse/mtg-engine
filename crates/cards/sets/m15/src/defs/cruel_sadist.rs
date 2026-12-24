use crate::helpers::*;
use crate::ids::CRUEL_SADIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Cruel Sadist: {B}, {T}, Pay 1 life: Put a +1/+1 counter on this creature.
// {2}{B}, {T}, Remove X +1/+1 counters from this creature: It deals X damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRUEL_SADIST,
        "Cruel Sadist",
        "{B}",
        &["Human", "Assassin"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::Tap, Cost::PayLife(1)],
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("{B}, {T}, Pay 1 life: Put a +1/+1 counter on this creature."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{B}"),
                Cost::Tap,
                Cost::RemoveXCounters(CounterKind::PlusOnePlusOne),
            ],
            vec![TargetSpec::creature()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
        )
        .with_text("{2}{B}, {T}, Remove X +1/+1 counters from this creature: It deals X damage to target creature."),
    )
}
