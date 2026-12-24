use crate::helpers::*;
use crate::ids::ROOFSTALKER_WIGHT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Roofstalker Wight: {1}{U}: This creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROOFSTALKER_WIGHT,
        "Roofstalker Wight",
        "{1}{B}",
        &["Zombie"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Flying),
        )
        .with_text("{1}{U}: This creature gains flying until end of turn."),
    )
}
