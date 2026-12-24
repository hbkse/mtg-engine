use crate::ids::DEBT_OF_LOYALTY;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Debt of Loyalty: Regenerate target creature. You gain control of that creature if it regenerates this way.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEBT_OF_LOYALTY, "Debt of Loyalty", "{1}{W}{W}").spell(
        vec![TargetSpec::creature()],
        // Rule 611.2a: the control change has no duration.
        Effect::regenerate_then(
            Objects::Target(0),
            Effect::GainControl {
                what: Objects::Triggering,
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
        ),
    )
}
