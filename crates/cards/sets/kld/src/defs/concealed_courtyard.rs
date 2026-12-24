use crate::helpers::*;
use crate::ids::CONCEALED_COURTYARD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Concealed Courtyard: This land enters tapped unless you control two or fewer other lands.
// {T}: Add {W} or {B}.
pub fn card() -> CardDefinition {
    fastland(CONCEALED_COURTYARD, "Concealed Courtyard", [White, Black])
}
