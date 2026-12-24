use crate::helpers::*;
use crate::ids::GASEOUS_ANOMALY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Gaseous Anomaly: {T}: Add {C}.
// {5}{U}, {T}, Sacrifice this land: Draw two cards. Create a tapped Planet land token named New Planet with "{T}: Add one mana of any color."
pub fn card() -> CardDefinition {
    trk_anomaly(
        GASEOUS_ANOMALY,
        "Gaseous Anomaly",
        "{5}{U}",
        vec![],
        Effect::draw(2),
        "{5}{U}, {T}, Sacrifice this land: Draw two cards. Create a tapped Planet land token named New Planet with \"{T}: Add one mana of any color.\"",
    )
}
