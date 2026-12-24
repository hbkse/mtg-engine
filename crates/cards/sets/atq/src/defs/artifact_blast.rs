use crate::ids::ARTIFACT_BLAST;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Artifact Blast: Counter target artifact spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ARTIFACT_BLAST, "Artifact Blast", "{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().with_type(CardType::Artifact),
        )],
        Effect::counter(0),
    )
}
