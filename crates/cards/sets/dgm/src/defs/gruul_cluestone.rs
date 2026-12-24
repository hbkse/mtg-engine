use crate::helpers::cluestone;
use crate::ids::GRUUL_CLUESTONE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Gruul Cluestone: {T}: Add {R} or {G}.
// {R}{G}, {T}, Sacrifice this artifact: Draw a card.
pub fn card() -> CardDefinition {
    cluestone(
        GRUUL_CLUESTONE,
        "Gruul Cluestone",
        [ManaType::Red, ManaType::Green],
        "RG",
    )
}
