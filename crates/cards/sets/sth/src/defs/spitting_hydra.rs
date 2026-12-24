use crate::helpers::*;
use crate::ids::SPITTING_HYDRA;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spitting Hydra: This creature enters with four +1/+1 counters on it.
// {1}{R}, Remove a +1/+1 counter from this creature: It deals 1 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPITTING_HYDRA,
        "Spitting Hydra",
        "{3}{R}{R}",
        &["Hydra"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(4),
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{R}"),
                Cost::RemoveCounters {
                    counter: CounterKind::PlusOnePlusOne,
                    count: 1,
                },
            ],
            vec![TargetSpec::creature()],
            Effect::damage(1, 0),
        )
        .with_text("{1}{R}, Remove a +1/+1 counter from this creature: It deals 1 damage to target creature."),
    )
}
