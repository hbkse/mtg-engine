use crate::ids::CRUSH;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Crush: Destroy target noncreature artifact.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CRUSH, "Crush", "{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .except(ObjectFilter::creature()),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
