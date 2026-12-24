use crate::helpers::cluestone;
use crate::ids::IZZET_CLUESTONE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Izzet Cluestone: {T}: Add {U} or {R}.
// {U}{R}, {T}, Sacrifice this artifact: Draw a card.
pub fn card() -> CardDefinition {
    cluestone(
        IZZET_CLUESTONE,
        "Izzet Cluestone",
        [ManaType::Blue, ManaType::Red],
        "UR",
    )
}
