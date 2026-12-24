use crate::helpers::*;
use crate::ids::HISOKAS_DEFIANCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Hisoka's Defiance: Counter target Spirit or Arcane spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HISOKAS_DEFIANCE, "Hisoka's Defiance", "{1}{U}").spell(
        vec![TargetSpec::object(spirit_or_arcane())],
        Effect::counter(0),
    )
}
