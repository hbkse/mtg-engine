use crate::helpers::*;
use crate::ids::WINDURST_FEDERATION_CENTER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Green, White};

// Windurst, Federation Center: This land enters tapped.
// {T}: Add {G} or {W}.
pub fn card() -> CardDefinition {
    town(
        WINDURST_FEDERATION_CENTER,
        "Windurst, Federation Center",
        [Green, White],
    )
}
