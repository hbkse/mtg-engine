use crate::helpers::*;
use crate::ids::THE_MONUMENTAL_FACADE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects};
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Monumental Facade: This land enters with two oil counters on it.
// {T}: Add {C}.
// {T}, Remove an oil counter from this land: Put an oil counter on target artifact or creature you control. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::land(THE_MONUMENTAL_FACADE, "The Monumental Facade")
        .with_subtypes(&["Sphere"])
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: oil(),
            count: Amount::Fixed(2),
            condition: None,
        }))
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated_sorcery(
                vec![
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: oil(),
                        count: 1,
                    },
                ],
                vec![TargetSpec::object(artifact_or_creature().you_control())],
                put_counters(Objects::Target(0), oil(), 1),
            )
            .with_text("{T}, Remove an oil counter from this land: Put an oil counter on target artifact or creature you control. Activate only as a sorcery."),
        )
}
