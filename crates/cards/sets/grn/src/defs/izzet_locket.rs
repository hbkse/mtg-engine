use crate::helpers::locket;
use crate::ids::IZZET_LOCKET;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Izzet Locket: {T}: Add {U} or {R}.
// {U/R}{U/R}{U/R}{U/R}, {T}, Sacrifice this artifact: Draw two cards.
pub fn card() -> CardDefinition {
    locket(
        IZZET_LOCKET,
        "Izzet Locket",
        [ManaType::Blue, ManaType::Red],
        "U/R",
    )
}
