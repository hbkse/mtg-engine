use crate::helpers::*;
use crate::ids::FERAL_INSTINCT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Feral Instinct: Target creature gets +1/+1 until end of turn.
// Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FERAL_INSTINCT, "Feral Instinct", "{1}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::pump(0, 1, 1), draw_next_upkeep()]),
    )
}
