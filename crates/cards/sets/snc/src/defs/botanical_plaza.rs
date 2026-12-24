use crate::helpers::*;
use crate::ids::BOTANICAL_PLAZA;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Botanical Plaza: This land enters tapped.
// {T}: Add {G} or {W}.
// {2}{G}{W}, {T}, Sacrifice this land: Draw a card.
pub fn card() -> CardDefinition {
    sac_draw_dual_for(
        BOTANICAL_PLAZA,
        "Botanical Plaza",
        [Green, White],
        "{2}{G}{W}",
    )
}
