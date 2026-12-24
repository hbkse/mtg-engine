use crate::helpers::*;
use crate::ids::WALL_OF_PINE_NEEDLES;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Wall of Pine Needles: Defender (This creature can't attack.)
// {G}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WALL_OF_PINE_NEEDLES,
        "Wall of Pine Needles",
        "{3}{G}",
        &["Plant", "Wall"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::activated(vec![mana("{G}")], vec![], Effect::regenerate(Objects::This))
            .with_text("{G}: Regenerate this creature."),
    )
}
