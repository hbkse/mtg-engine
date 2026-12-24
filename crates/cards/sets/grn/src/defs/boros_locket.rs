use crate::helpers::locket;
use crate::ids::BOROS_LOCKET;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Boros Locket: {T}: Add {R} or {W}.
// {R/W}{R/W}{R/W}{R/W}, {T}, Sacrifice this artifact: Draw two cards.
pub fn card() -> CardDefinition {
    locket(
        BOROS_LOCKET,
        "Boros Locket",
        [ManaType::Red, ManaType::White],
        "R/W",
    )
}
