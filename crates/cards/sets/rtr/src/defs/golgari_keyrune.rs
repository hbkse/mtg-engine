use crate::helpers::*;
use crate::ids::GOLGARI_KEYRUNE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Golgari Keyrune: {T}: Add {B} or {G}.
// {B}{G}: This artifact becomes a 2/2 black and green Insect artifact creature with deathtouch until end of turn.
pub fn card() -> CardDefinition {
    keyrune(
        GOLGARI_KEYRUNE,
        "Golgari Keyrune",
        [Black, Green],
        "{B}{G}",
        ("Insect", 2, 2),
        vec![Ability::Keyword(Keyword::Deathtouch)],
        vec![],
        "{B}{G}: This artifact becomes a 2/2 black and green Insect artifact creature with deathtouch until end of turn.",
    )
}
