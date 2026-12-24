use crate::helpers::*;
use crate::ids::VAULT_OF_CHAMPIONS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Vault of Champions: This land enters tapped unless you have two or more opponents.
// {T}: Add {W} or {B}.
pub fn card() -> CardDefinition {
    two_opponents_land(VAULT_OF_CHAMPIONS, "Vault of Champions", [White, Black])
}
