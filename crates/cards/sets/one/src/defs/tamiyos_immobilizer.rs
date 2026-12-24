use crate::helpers::*;
use crate::ids::TAMIYOS_IMMOBILIZER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tamiyo's Immobilizer: This artifact enters with four oil counters on it.
// {T}, Remove an oil counter from this artifact: Tap target artifact or creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TAMIYOS_IMMOBILIZER, "Tamiyo's Immobilizer", "{3}{U}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: oil(),
            count: Amount::Fixed(4),
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: oil(),
                        count: 1,
                    },
                ],
                vec![TargetSpec::object(artifact_or_creature())],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text(
                "{T}, Remove an oil counter from this artifact: Tap target artifact or creature.",
            ),
        )
}
