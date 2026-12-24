use crate::helpers::*;
use crate::ids::CARRION_WALL;
use mtg_engine_core::ability::{Ability, Keyword::Defender};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Carrion Wall: Defender (This creature can't attack.)
// {1}{B}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CARRION_WALL, "Carrion Wall", "{1}{B}{B}", &["Wall"], 3, 2)
        .with_keywords(&[Defender])
        .with_ability(
            Ability::activated(
                vec![mana("{1}{B}")],
                vec![],
                Effect::regenerate(Objects::This),
            )
            .with_text("{1}{B}: Regenerate this creature."),
        )
}
