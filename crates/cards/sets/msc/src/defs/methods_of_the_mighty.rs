use crate::helpers::*;
use crate::ids::METHODS_OF_THE_MIGHTY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Methods of the Mighty: Choose one or more —
// • Destroy target artifact.
// • Destroy target tapped creature.
// • Put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(METHODS_OF_THE_MIGHTY, "Methods of the Mighty", "{3}{W}")
        .modal_choose(
            3,
            false,
            vec![
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().with_type(CardType::Artifact),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
                    Effect::Destroy(Objects::Target(0)),
                ),
                (
                    vec![],
                    plus_one_counter_on(Objects::Matching(creatures_you_control())),
                ),
            ],
        )
        .choosing_at_least(1)
}
