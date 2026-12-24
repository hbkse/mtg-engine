use crate::helpers::*;
use crate::ids::SIMIC_KEYRUNE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Simic Keyrune: {T}: Add {G} or {U}.
// {G}{U}: This artifact becomes a 2/3 green and blue Crab artifact creature with hexproof until end of turn. (It can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    keyrune(
        SIMIC_KEYRUNE,
        "Simic Keyrune",
        [Green, Blue],
        "{G}{U}",
        ("Crab", 2, 3),
        vec![Ability::Keyword(Keyword::Hexproof)],
        vec![],
        "{G}{U}: This artifact becomes a 2/3 green and blue Crab artifact creature with hexproof until end of turn. (It can't be the target of spells or abilities your opponents control.)",
    )
}
