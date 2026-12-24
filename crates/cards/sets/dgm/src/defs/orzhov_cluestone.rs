use crate::helpers::cluestone;
use crate::ids::ORZHOV_CLUESTONE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Orzhov Cluestone: {T}: Add {W} or {B}.
// {W}{B}, {T}, Sacrifice this artifact: Draw a card.
pub fn card() -> CardDefinition {
    cluestone(
        ORZHOV_CLUESTONE,
        "Orzhov Cluestone",
        [ManaType::White, ManaType::Black],
        "WB",
    )
}
