use crate::ids::ARCBOUND_JAVELINEER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Arcbound Javelineer: {T}, Remove X +1/+1 counters from this creature: It deals X damage to target attacking or blocking creature.
// Modular 1 (This creature enters with a +1/+1 counter on it. When it dies, you may put its +1/+1 counters on target artifact creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCBOUND_JAVELINEER,
        "Arcbound Javelineer",
        "{W}",
        &["Soldier"],
        0,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::RemoveXCounters(CounterKind::PlusOnePlusOne),
            ],
            vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
        )
        .with_text("{T}, Remove X +1/+1 counters from this creature: It deals X damage to target attacking or blocking creature."),
    )
    .modular(1)
}
