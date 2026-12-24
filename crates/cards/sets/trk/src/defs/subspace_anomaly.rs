use crate::helpers::*;
use crate::ids::SUBSPACE_ANOMALY;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Subspace Anomaly: {T}: Add {C}.
// {4}{W}, {T}, Sacrifice this land: Create two 1/1 red Officer creature tokens. Create a tapped Planet land token named New Planet with "{T}: Add one mana of any color."
pub fn card() -> CardDefinition {
    trk_anomaly(
        SUBSPACE_ANOMALY,
        "Subspace Anomaly",
        "{4}{W}",
        vec![],
        Effect::create_tokens(token("trk", token_ids::OFFICER), 2),
        "{4}{W}, {T}, Sacrifice this land: Create two 1/1 red Officer creature tokens. Create a tapped Planet land token named New Planet with \"{T}: Add one mana of any color.\"",
    )
}
