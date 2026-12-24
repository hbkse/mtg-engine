use crate::helpers::cluestone;
use crate::ids::GOLGARI_CLUESTONE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Golgari Cluestone: {T}: Add {B} or {G}.
// {B}{G}, {T}, Sacrifice this artifact: Draw a card.
pub fn card() -> CardDefinition {
    cluestone(
        GOLGARI_CLUESTONE,
        "Golgari Cluestone",
        [ManaType::Black, ManaType::Green],
        "BG",
    )
}
