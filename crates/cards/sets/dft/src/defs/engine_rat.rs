use crate::helpers::*;
use crate::ids::ENGINE_RAT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Engine Rat: Deathtouch
// {5}{B}: Each opponent loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ENGINE_RAT, "Engine Rat", "{B}", &["Zombie", "Rat"], 1, 1)
        .with_keywords(&[Keyword::Deathtouch])
        .with_ability(
            Ability::activated(
                vec![mana("{5}{B}")],
                vec![],
                lose(2, PlayerRef::EachOpponent),
            )
            .with_text("{5}{B}: Each opponent loses 2 life."),
        )
}
