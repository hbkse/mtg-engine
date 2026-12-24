use crate::helpers::*;
use crate::ids::BRIBERS_PURSE;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Briber's Purse: This artifact enters with X gem counters on it.
// {1}, {T}, Remove a gem counter from this artifact: Target creature can't attack or block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BRIBERS_PURSE, "Briber's Purse", "{X}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("gem"),
            count: Amount::X,
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: named("gem"),
                        count: 1,
                    },
                ],
                vec![TargetSpec::creature()],
                Effect::restrict(Objects::Target(0), Restriction::CantAttackOrBlock),
            )
            .with_text("{1}, {T}, Remove a gem counter from this artifact: Target creature can't attack or block this turn."),
        )
}
