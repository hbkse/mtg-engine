use crate::helpers::*;
use crate::ids::PYM_TECHNOLOGIES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Pym Technologies: This land enters tapped. When this land enters, you gain 1 life. {T}: Add {G} or {U}.
pub fn card() -> CardDefinition {
    gain_land(PYM_TECHNOLOGIES, "Pym Technologies", [Green, Blue])
}
