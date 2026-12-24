use crate::helpers::*;
use crate::ids::WOODRIPPER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Woodripper: Fading 3 (This creature enters with three fade counters on it. At the beginning of your upkeep, remove a fade counter from it. If you can't, sacrifice it.)
// {1}, Remove a fade counter from this creature: Destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WOODRIPPER, "Woodripper", "{3}{G}{G}", &["Beast"], 4, 6)
        .fading(3)
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::RemoveCounters {
                        counter: CounterKind::fade(),
                        count: 1,
                    },
                ],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{1}, Remove a fade counter from this creature: Destroy target artifact."),
        )
}
