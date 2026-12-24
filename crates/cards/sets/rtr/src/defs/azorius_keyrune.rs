use crate::helpers::*;
use crate::ids::AZORIUS_KEYRUNE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Azorius Keyrune: {T}: Add {W} or {U}.
// {W}{U}: This artifact becomes a 2/2 white and blue Bird artifact creature with flying until end of turn.
pub fn card() -> CardDefinition {
    keyrune(
        AZORIUS_KEYRUNE,
        "Azorius Keyrune",
        [White, Blue],
        "{W}{U}",
        ("Bird", 2, 2),
        vec![Ability::Keyword(Keyword::Flying)],
        vec![],
        "{W}{U}: This artifact becomes a 2/2 white and blue Bird artifact creature with flying until end of turn.",
    )
}
