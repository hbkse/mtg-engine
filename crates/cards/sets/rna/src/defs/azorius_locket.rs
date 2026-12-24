use crate::helpers::locket;
use crate::ids::AZORIUS_LOCKET;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Azorius Locket: {T}: Add {W} or {U}.
// {W/U}{W/U}{W/U}{W/U}, {T}, Sacrifice this artifact: Draw two cards.
pub fn card() -> CardDefinition {
    locket(
        AZORIUS_LOCKET,
        "Azorius Locket",
        [ManaType::White, ManaType::Blue],
        "W/U",
    )
}
