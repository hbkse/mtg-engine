use crate::helpers::*;
use crate::ids::BIRNIN_ZANA_PLAZA;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Birnin Zana Plaza: This land enters tapped. When this land enters, you gain 1 life. {T}: Add {G} or {W}.
pub fn card() -> CardDefinition {
    gain_land(BIRNIN_ZANA_PLAZA, "Birnin Zana Plaza", [Green, White])
}
