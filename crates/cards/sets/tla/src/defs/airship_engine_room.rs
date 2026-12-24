use crate::helpers::*;
use crate::ids::AIRSHIP_ENGINE_ROOM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Airship Engine Room: This land enters tapped.
// {T}: Add {U} or {R}.
// {4}, {T}, Sacrifice this land: Draw a card.
pub fn card() -> CardDefinition {
    sac_draw_dual(AIRSHIP_ENGINE_ROOM, "Airship Engine Room", [Blue, Red])
}
