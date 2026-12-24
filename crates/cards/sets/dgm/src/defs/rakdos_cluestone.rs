use crate::helpers::cluestone;
use crate::ids::RAKDOS_CLUESTONE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Rakdos Cluestone: {T}: Add {B} or {R}.
// {B}{R}, {T}, Sacrifice this artifact: Draw a card.
pub fn card() -> CardDefinition {
    cluestone(
        RAKDOS_CLUESTONE,
        "Rakdos Cluestone",
        [ManaType::Black, ManaType::Red],
        "BR",
    )
}
