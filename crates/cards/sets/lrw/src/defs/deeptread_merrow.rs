use crate::helpers::*;
use crate::ids::DEEPTREAD_MERROW;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Deeptread Merrow: {U}: This creature gains islandwalk until end of turn. (It can't be blocked as long as defending player controls an Island.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEEPTREAD_MERROW,
        "Deeptread Merrow",
        "{1}{U}",
        &["Merfolk", "Rogue"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Islandwalk),
        )
        .with_text("{U}: This creature gains islandwalk until end of turn."),
    )
}
