use crate::helpers::*;
use crate::ids::ALTARS_LIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Altar's Light: Exile target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ALTARS_LIGHT, "Altar's Light", "{2}{W}{W}").spell(
        vec![TargetSpec::object(artifact_or_enchantment())],
        Effect::exile(Objects::Target(0)),
    )
}
