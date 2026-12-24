use crate::ids::MOMENT_OF_SILENCE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Moment of Silence: Target player skips their next combat phase this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MOMENT_OF_SILENCE, "Moment of Silence", "{W}").spell(
        vec![TargetSpec::player()],
        Effect::skip_next_combat_phase_this_turn(PlayerRef::Target(0)),
    )
}
