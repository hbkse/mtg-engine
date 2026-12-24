use crate::ids::BREAK_OPEN;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Break Open: Turn target face-down creature an opponent controls face up.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BREAK_OPEN, "Break Open", "{1}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().face_down(true).opponent_controls(),
        )],
        Effect::TurnFaceUp(Objects::Target(0)),
    )
}
