use crate::helpers::*;
use crate::ids::WALL_OF_BRAMBLES;
use mtg_engine_core::ability::{Ability, Keyword::Defender};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Wall of Brambles: Defender (This creature can't attack.)
// {G}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WALL_OF_BRAMBLES,
        "Wall of Brambles",
        "{2}{G}",
        &["Plant", "Wall"],
        2,
        3,
    )
    .with_keywords(&[Defender])
    .with_ability(
        Ability::activated(vec![mana("{G}")], vec![], Effect::regenerate(Objects::This))
            .with_text("{G}: Regenerate this creature."),
    )
}
