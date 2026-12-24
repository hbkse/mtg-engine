use crate::helpers::*;
use crate::ids::EMERALD_DRAGONFLY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Emerald Dragonfly: Flying
// {G}{G}: This creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMERALD_DRAGONFLY,
        "Emerald Dragonfly",
        "{1}{G}",
        &["Insect"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{G}{G}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
        )
        .with_text("{G}{G}: This creature gains first strike until end of turn."),
    )
}
