use crate::helpers::*;
use crate::ids::STEEPLE_CREEPER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Steeple Creeper: {3}{U}: This creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STEEPLE_CREEPER,
        "Steeple Creeper",
        "{2}{G}",
        &["Frog", "Snake"],
        4,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{U}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Flying),
        )
        .with_text("{3}{U}: This creature gains flying until end of turn."),
    )
}
