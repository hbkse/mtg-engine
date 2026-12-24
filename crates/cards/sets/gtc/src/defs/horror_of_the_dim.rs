use crate::helpers::*;
use crate::ids::HORROR_OF_THE_DIM;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Horror of the Dim: {U}: This creature gains hexproof until end of turn. (It can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HORROR_OF_THE_DIM,
        "Horror of the Dim",
        "{4}{B}",
        &["Horror"],
        3,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Hexproof),
        )
        .with_text("{U}: This creature gains hexproof until end of turn. (It can't be the target of spells or abilities your opponents control.)"),
    )
}
