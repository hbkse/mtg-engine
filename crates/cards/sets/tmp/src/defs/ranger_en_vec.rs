use crate::helpers::*;
use crate::ids::RANGER_EN_VEC;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Ranger en-Vec: First strike
// {G}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RANGER_EN_VEC,
        "Ranger en-Vec",
        "{1}{G}{W}",
        &["Human", "Soldier", "Archer", "Ranger"],
        2,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::activated(vec![mana("{G}")], vec![], Effect::regenerate(Objects::This))
            .with_text("{G}: Regenerate this creature."),
    )
}
