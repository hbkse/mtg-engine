use crate::helpers::*;
use crate::ids::LIVING_WALL;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};

// Living Wall: Defender (This creature can't attack.)
// {1}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LIVING_WALL, "Living Wall", "{4}", &["Wall"], 0, 6)
        .also_type(Artifact)
        .with_keywords(&[Defender])
        .with_ability(
            Ability::activated(vec![mana("{1}")], vec![], Effect::regenerate(Objects::This))
                .with_text("{1}: Regenerate this creature."),
        )
}
