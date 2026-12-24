use crate::helpers::*;
use crate::ids::A_I_M_LABS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// A.I.M. Labs: This land enters tapped. When this land enters, you gain 1 life. {T}: Add {U} or {B}.
pub fn card() -> CardDefinition {
    gain_land(A_I_M_LABS, "A.I.M. Labs", [Blue, Black])
}
