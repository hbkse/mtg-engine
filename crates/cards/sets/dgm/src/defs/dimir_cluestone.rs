use crate::helpers::cluestone;
use crate::ids::DIMIR_CLUESTONE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Dimir Cluestone: {T}: Add {U} or {B}.
// {U}{B}, {T}, Sacrifice this artifact: Draw a card.
pub fn card() -> CardDefinition {
    cluestone(
        DIMIR_CLUESTONE,
        "Dimir Cluestone",
        [ManaType::Blue, ManaType::Black],
        "UB",
    )
}
