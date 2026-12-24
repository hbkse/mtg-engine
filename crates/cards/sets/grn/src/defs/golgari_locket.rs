use crate::helpers::locket;
use crate::ids::GOLGARI_LOCKET;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Golgari Locket: {T}: Add {B} or {G}.
// {B/G}{B/G}{B/G}{B/G}, {T}, Sacrifice this artifact: Draw two cards.
pub fn card() -> CardDefinition {
    locket(
        GOLGARI_LOCKET,
        "Golgari Locket",
        [ManaType::Black, ManaType::Green],
        "B/G",
    )
}
