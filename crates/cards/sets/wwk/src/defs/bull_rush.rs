use crate::ids::BULL_RUSH;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bull Rush: Target creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BULL_RUSH, "Bull Rush", "{R}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 2, 0))
}
