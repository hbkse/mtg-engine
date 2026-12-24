use crate::helpers::*;
use crate::ids::HYDRA_TRAINER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hydra Trainer: You may exert this creature as it attacks. When you do, target creature gets +X/+X until end of turn, where X is the number of counters on permanents you control. (An exerted creature won't untap during your next untap step.)
// {2}{G}: Adapt 2. (If this creature has no +1/+1 counters on it, put two +1/+1 counters on it.)
pub fn card() -> CardDefinition {
    let counters = || Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::permanent().you_control()),
        what: Aggregate::TotalCountersOfAllKinds,
    };
    CardDefinition::creature(
        HYDRA_TRAINER,
        "Hydra Trainer",
        "{1}{G}",
        &["Human", "Warrior"],
        1,
        1,
    )
    .with_ability(Ability::exert_as_it_attacks())
    // Rules 701.43d / 607.2h: the linked "when you do".
    .with_ability(
        Ability::triggered(
            Trigger::exerted_as_it_attacks(),
            vec![TargetSpec::creature()],
            // Rule 608.2h: X is counted once, as it resolves.
            Effect::Pump {
                what: Objects::Target(0),
                power: counters(),
                toughness: counters(),
            },
        )
        .with_text("When you do, target creature gets +X/+X until end of turn, where X is the number of counters on permanents you control."),
    )
    .with_ability(
        Ability::activated(vec![mana("{2}{G}")], vec![], Effect::adapt(2))
            .with_text("{2}{G}: Adapt 2."),
    )
}
