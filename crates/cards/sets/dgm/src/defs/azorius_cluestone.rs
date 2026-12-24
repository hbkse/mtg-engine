use crate::helpers::cluestone;
use crate::ids::AZORIUS_CLUESTONE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Azorius Cluestone: {T}: Add {W} or {U}.
// {W}{U}, {T}, Sacrifice this artifact: Draw a card.
pub fn card() -> CardDefinition {
    cluestone(
        AZORIUS_CLUESTONE,
        "Azorius Cluestone",
        [ManaType::White, ManaType::Blue],
        "WU",
    )
}
