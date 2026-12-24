use crate::helpers::*;
use crate::ids::SHORE_SNAPPER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Shore Snapper: {U}: This creature gains islandwalk until end of turn. (It can't be blocked as long as defending player controls an Island.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHORE_SNAPPER, "Shore Snapper", "{2}{B}", &["Beast"], 2, 2)
        .with_ability(
            Ability::activated(
                vec![mana("{U}")],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Islandwalk),
            )
            .with_text("{U}: This creature gains islandwalk until end of turn."),
        )
}
