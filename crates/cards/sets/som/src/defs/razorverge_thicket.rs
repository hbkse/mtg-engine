use crate::helpers::*;
use crate::ids::RAZORVERGE_THICKET;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Razorverge Thicket: This land enters tapped unless you control two or fewer other lands.
// {T}: Add {G} or {W}.
pub fn card() -> CardDefinition {
    fastland(RAZORVERGE_THICKET, "Razorverge Thicket", [Green, White])
}
