use crate::ids::ALLEY_EVASION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Alley Evasion: Choose one —
// • Target creature you control gets +1/+2 until end of turn.
// • Return target creature you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ALLEY_EVASION, "Alley Evasion", "{W}").modal(vec![
        (
            vec![TargetSpec::object(ObjectFilter::creature().you_control())],
            Effect::pump(0, 1, 2),
        ),
        (
            vec![TargetSpec::object(ObjectFilter::creature().you_control())],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
    ])
}
