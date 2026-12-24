use crate::helpers::locket;
use crate::ids::SELESNYA_LOCKET;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Selesnya Locket: {T}: Add {G} or {W}.
// {G/W}{G/W}{G/W}{G/W}, {T}, Sacrifice this artifact: Draw two cards.
pub fn card() -> CardDefinition {
    locket(
        SELESNYA_LOCKET,
        "Selesnya Locket",
        [ManaType::Green, ManaType::White],
        "G/W",
    )
}
