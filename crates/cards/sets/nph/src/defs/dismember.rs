use crate::ids::DISMEMBER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Dismember: ({B/P} can be paid with either {B} or 2 life.)
// Target creature gets -5/-5 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DISMEMBER, "Dismember", "{1}{B/P}{B/P}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -5, -5))
}
