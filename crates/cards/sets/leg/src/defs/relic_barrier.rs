use crate::ids::RELIC_BARRIER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Relic Barrier: {T}: Tap target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RELIC_BARRIER, "Relic Barrier", "{2}").with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{T}: Tap target artifact."),
    )
}
