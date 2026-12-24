use crate::ids::TAR_SNARE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Tar Snare: Target creature gets -3/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TAR_SNARE, "Tar Snare", "{2}{B}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -3, -2))
}
