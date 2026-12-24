use crate::helpers::*;
use crate::ids::KOR_SKY_CLIMBER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Kor Sky Climber: {1}{W}: This creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOR_SKY_CLIMBER,
        "Kor Sky Climber",
        "{2}{W}",
        &["Kor", "Soldier", "Ally"],
        3,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Flying),
        )
        .with_text("{1}{W}: This creature gains flying until end of turn."),
    )
}
