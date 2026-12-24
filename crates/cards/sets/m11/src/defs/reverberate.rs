use crate::helpers::*;
use crate::ids::REVERBERATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Reverberate: Copy target instant or sorcery spell. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REVERBERATE, "Reverberate", "{R}{R}").spell(
        vec![TargetSpec::object(instant_or_sorcery_spell())],
        // Rule 707.10c: the copy's controller may choose new targets.
        Effect::copy_spell(0),
    )
}
