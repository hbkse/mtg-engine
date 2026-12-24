use crate::ids::CYBER_CONVERSION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mechanics::face_down::FaceDown;
use mtg_engine_core::target::TargetSpec;

// Cyber Conversion: Turn target creature face down. It's a 2/2 Cyberman artifact creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CYBER_CONVERSION, "Cyber Conversion", "{U}{U}").spell(
        vec![TargetSpec::creature()],
        // Rule 708.2.
        Effect::TurnFaceDownAs {
            what: Objects::Target(0),
            face_down: FaceDown::stated_artifact(2, 2, Some("Cyberman")),
        },
    )
}
