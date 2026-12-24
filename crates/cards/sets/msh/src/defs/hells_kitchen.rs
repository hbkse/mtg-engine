use crate::helpers::*;
use crate::ids::HELLS_KITCHEN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Hell's Kitchen: This land enters tapped. When this land enters, you gain 1 life. {T}: Add {B} or {R}.
pub fn card() -> CardDefinition {
    gain_land(HELLS_KITCHEN, "Hell's Kitchen", [Black, Red])
}
