use crate::helpers::cluestone;
use crate::ids::SIMIC_CLUESTONE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Simic Cluestone: {T}: Add {G} or {U}.
// {G}{U}, {T}, Sacrifice this artifact: Draw a card.
pub fn card() -> CardDefinition {
    cluestone(
        SIMIC_CLUESTONE,
        "Simic Cluestone",
        [ManaType::Green, ManaType::Blue],
        "GU",
    )
}
