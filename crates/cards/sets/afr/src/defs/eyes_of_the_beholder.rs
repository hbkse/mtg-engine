use crate::ids::EYES_OF_THE_BEHOLDER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Eyes of the Beholder: Target creature gets -11/-11 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EYES_OF_THE_BEHOLDER, "Eyes of the Beholder", "{4}{B}{B}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -11, -11))
}
