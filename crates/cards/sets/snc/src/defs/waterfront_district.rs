use crate::helpers::*;
use crate::ids::WATERFRONT_DISTRICT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Waterfront District: This land enters tapped.
// {T}: Add {U} or {B}.
// {2}{U}{B}, {T}, Sacrifice this land: Draw a card.
pub fn card() -> CardDefinition {
    sac_draw_dual_for(
        WATERFRONT_DISTRICT,
        "Waterfront District",
        [Blue, Black],
        "{2}{U}{B}",
    )
}
