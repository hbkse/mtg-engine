use crate::helpers::*;
use crate::ids::SPATIAL_ANOMALY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Spatial Anomaly: {T}: Add {C}.
// {4}{R}, {T}, Sacrifice this land: It deals 2 damage to target creature. Create a tapped Planet land token named New Planet with "{T}: Add one mana of any color."
pub fn card() -> CardDefinition {
    trk_anomaly(
        SPATIAL_ANOMALY,
        "Spatial Anomaly",
        "{4}{R}",
        vec![TargetSpec::creature()],
        Effect::damage(2, 0),
        "{4}{R}, {T}, Sacrifice this land: It deals 2 damage to target creature. Create a tapped Planet land token named New Planet with \"{T}: Add one mana of any color.\"",
    )
}
