use crate::helpers::*;
use crate::ids::GRUUL_KEYRUNE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Gruul Keyrune: {T}: Add {R} or {G}.
// {R}{G}: This artifact becomes a 3/2 red and green Beast artifact creature with trample until end of turn.
pub fn card() -> CardDefinition {
    keyrune(
        GRUUL_KEYRUNE,
        "Gruul Keyrune",
        [Red, Green],
        "{R}{G}",
        ("Beast", 3, 2),
        vec![Ability::Keyword(Keyword::Trample)],
        vec![],
        "{R}{G}: This artifact becomes a 3/2 red and green Beast artifact creature with trample until end of turn.",
    )
}
