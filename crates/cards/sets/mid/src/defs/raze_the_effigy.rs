use crate::ids::RAZE_THE_EFFIGY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Raze the Effigy: Choose one —
// • Destroy target artifact.
// • Target attacking creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RAZE_THE_EFFIGY, "Raze the Effigy", "{R}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::pump(0, 2, 2),
        ),
    ])
}
