use crate::helpers::*;
use crate::ids::ORZHOV_KEYRUNE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Orzhov Keyrune: {T}: Add {W} or {B}.
// {W}{B}: This artifact becomes a 1/4 white and black Thrull artifact creature with lifelink until end of turn.
pub fn card() -> CardDefinition {
    keyrune(
        ORZHOV_KEYRUNE,
        "Orzhov Keyrune",
        [White, Black],
        "{W}{B}",
        ("Thrull", 1, 4),
        vec![Ability::Keyword(Keyword::Lifelink)],
        vec![],
        "{W}{B}: This artifact becomes a 1/4 white and black Thrull artifact creature with lifelink until end of turn.",
    )
}
