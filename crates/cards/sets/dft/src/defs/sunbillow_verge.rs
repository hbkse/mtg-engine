use crate::helpers::*;
use crate::ids::SUNBILLOW_VERGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Red, White};

// Sunbillow Verge: {T}: Add {W}.
// {T}: Add {R}. Activate only if you control a Mountain or a Plains.
pub fn card() -> CardDefinition {
    verge(
        SUNBILLOW_VERGE,
        "Sunbillow Verge",
        White,
        Red,
        ["Mountain", "Plains"],
    )
}
