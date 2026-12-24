use crate::helpers::locket;
use crate::ids::RAKDOS_LOCKET;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Rakdos Locket: {T}: Add {B} or {R}.
// {B/R}{B/R}{B/R}{B/R}, {T}, Sacrifice this artifact: Draw two cards.
pub fn card() -> CardDefinition {
    locket(
        RAKDOS_LOCKET,
        "Rakdos Locket",
        [ManaType::Black, ManaType::Red],
        "B/R",
    )
}
