use crate::helpers::*;
use crate::ids::SKYBRIDGE_TOWERS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Skybridge Towers: This land enters tapped.
// {T}: Add {W} or {U}.
// {2}{W}{U}, {T}, Sacrifice this land: Draw a card.
pub fn card() -> CardDefinition {
    sac_draw_dual_for(
        SKYBRIDGE_TOWERS,
        "Skybridge Towers",
        [White, Blue],
        "{2}{W}{U}",
    )
}
