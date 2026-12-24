use crate::helpers::locket;
use crate::ids::GRUUL_LOCKET;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Gruul Locket: {T}: Add {R} or {G}.
// {R/G}{R/G}{R/G}{R/G}, {T}, Sacrifice this artifact: Draw two cards.
pub fn card() -> CardDefinition {
    locket(
        GRUUL_LOCKET,
        "Gruul Locket",
        [ManaType::Red, ManaType::Green],
        "R/G",
    )
}
