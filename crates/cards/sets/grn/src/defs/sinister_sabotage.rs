use crate::ids::SINISTER_SABOTAGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Sinister Sabotage: Counter target spell.
// Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SINISTER_SABOTAGE, "Sinister Sabotage", "{1}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![Effect::counter(0), Effect::surveil(1)]),
    )
}
