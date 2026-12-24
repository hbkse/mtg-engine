use crate::helpers::ice_age::homelands_land;
use crate::ids::WIZARDS_SCHOOL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Wizards' School: {T}: Add {C}.
// {1}, {T}: Add {U}.
// {2}, {T}: Add {W} or {B}.
pub fn card() -> CardDefinition {
    homelands_land(
        WIZARDS_SCHOOL,
        "Wizards' School",
        ManaType::Blue,
        [ManaType::White, ManaType::Black],
    )
}
