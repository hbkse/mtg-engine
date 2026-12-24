use crate::helpers::*;
use crate::ids::TRAMWAY_STATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Tramway Station: This land enters tapped.
// {T}: Add {B} or {R}.
// {2}{B}{R}, {T}, Sacrifice this land: Draw a card.
pub fn card() -> CardDefinition {
    sac_draw_dual_for(
        TRAMWAY_STATION,
        "Tramway Station",
        [Black, Red],
        "{2}{B}{R}",
    )
}
