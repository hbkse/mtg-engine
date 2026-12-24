use crate::helpers::locket;
use crate::ids::ORZHOV_LOCKET;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Orzhov Locket: {T}: Add {W} or {B}.
// {W/B}{W/B}{W/B}{W/B}, {T}, Sacrifice this artifact: Draw two cards.
pub fn card() -> CardDefinition {
    locket(
        ORZHOV_LOCKET,
        "Orzhov Locket",
        [ManaType::White, ManaType::Black],
        "W/B",
    )
}
