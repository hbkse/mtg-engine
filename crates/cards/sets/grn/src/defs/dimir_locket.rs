use crate::helpers::locket;
use crate::ids::DIMIR_LOCKET;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Dimir Locket: {T}: Add {U} or {B}.
// {U/B}{U/B}{U/B}{U/B}, {T}, Sacrifice this artifact: Draw two cards.
pub fn card() -> CardDefinition {
    locket(
        DIMIR_LOCKET,
        "Dimir Locket",
        [ManaType::Blue, ManaType::Black],
        "U/B",
    )
}
