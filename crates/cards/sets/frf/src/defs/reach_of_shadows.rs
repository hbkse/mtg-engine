use crate::ids::REACH_OF_SHADOWS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Reach of Shadows: Destroy target creature that's one or more colors.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REACH_OF_SHADOWS, "Reach of Shadows", "{4}{B}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().with(
            Predicate::ColorCount {
                min: Some(1),
                max: None,
            },
        ))],
        Effect::Destroy(Objects::Target(0)),
    )
}
