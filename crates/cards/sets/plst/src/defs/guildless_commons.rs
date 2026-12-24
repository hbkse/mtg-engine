use crate::helpers::*;
use crate::ids::GUILDLESS_COMMONS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Guildless Commons: This land enters tapped.
// When this land enters, return a land you control to its owner's hand.
// {T}: Add {C}{C}.
pub fn card() -> CardDefinition {
    karoo(
        GUILDLESS_COMMONS,
        "Guildless Commons",
        [Colorless, Colorless],
    )
}
