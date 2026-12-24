use crate::ids::WHISPER_OF_THE_DROSS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Whisper of the Dross: Target creature gets -1/-1 until end of turn. Proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(WHISPER_OF_THE_DROSS, "Whisper of the Dross", "{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::pump(0, -1, -1), Effect::Proliferate]),
    )
}
