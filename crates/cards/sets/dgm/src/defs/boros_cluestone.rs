use crate::helpers::cluestone;
use crate::ids::BOROS_CLUESTONE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Boros Cluestone: {T}: Add {R} or {W}.
// {R}{W}, {T}, Sacrifice this artifact: Draw a card.
pub fn card() -> CardDefinition {
    cluestone(
        BOROS_CLUESTONE,
        "Boros Cluestone",
        [ManaType::Red, ManaType::White],
        "RW",
    )
}
