use crate::helpers::locket;
use crate::ids::SIMIC_LOCKET;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Simic Locket: {T}: Add {G} or {U}.
// {G/U}{G/U}{G/U}{G/U}, {T}, Sacrifice this artifact: Draw two cards.
pub fn card() -> CardDefinition {
    locket(
        SIMIC_LOCKET,
        "Simic Locket",
        [ManaType::Green, ManaType::Blue],
        "G/U",
    )
}
