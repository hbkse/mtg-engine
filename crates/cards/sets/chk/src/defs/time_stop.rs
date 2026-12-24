use crate::ids::TIME_STOP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Time Stop: End the turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TIME_STOP, "Time Stop", "{4}{U}{U}").spell(vec![], Effect::EndTheTurn)
}
