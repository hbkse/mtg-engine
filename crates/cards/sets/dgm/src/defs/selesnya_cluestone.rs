use crate::helpers::cluestone;
use crate::ids::SELESNYA_CLUESTONE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Selesnya Cluestone: {T}: Add {G} or {W}.
// {G}{W}, {T}, Sacrifice this artifact: Draw a card.
pub fn card() -> CardDefinition {
    cluestone(
        SELESNYA_CLUESTONE,
        "Selesnya Cluestone",
        [ManaType::Green, ManaType::White],
        "GW",
    )
}
