use crate::helpers::*;
use crate::ids::SURGE_NODE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Surge Node: This artifact enters with six charge counters on it.
// {1}, {T}, Remove a charge counter from this artifact: Put a charge counter on target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SURGE_NODE, "Surge Node", "{1}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("charge"),
            count: Amount::Fixed(6),
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: named("charge"),
                        count: 1,
                    },
                ],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                )],
                put_counters(Objects::Target(0), named("charge"), 1),
            )
            .with_text("{1}, {T}, Remove a charge counter from this artifact: Put a charge counter on target artifact."),
        )
}
