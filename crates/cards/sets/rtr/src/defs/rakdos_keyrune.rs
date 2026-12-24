use crate::helpers::*;
use crate::ids::RAKDOS_KEYRUNE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Rakdos Keyrune: {T}: Add {B} or {R}.
// {B}{R}: This artifact becomes a 3/1 black and red Devil artifact creature with first strike until end of turn.
pub fn card() -> CardDefinition {
    keyrune(
        RAKDOS_KEYRUNE,
        "Rakdos Keyrune",
        [Black, Red],
        "{B}{R}",
        ("Devil", 3, 1),
        vec![Ability::Keyword(Keyword::FirstStrike)],
        vec![],
        "{B}{R}: This artifact becomes a 3/1 black and red Devil artifact creature with first strike until end of turn.",
    )
}
