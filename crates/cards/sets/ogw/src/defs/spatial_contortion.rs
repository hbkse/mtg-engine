use crate::ids::SPATIAL_CONTORTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Spatial Contortion: Target creature gets +3/-3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPATIAL_CONTORTION, "Spatial Contortion", "{1}{C}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 3, -3))
}
