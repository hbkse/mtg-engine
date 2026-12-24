use crate::helpers::*;
use crate::ids::WALL_OF_CORPSES;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wall of Corpses: Defender (This creature can't attack.)
// {B}, Sacrifice this creature: Destroy target creature this creature is blocking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WALL_OF_CORPSES,
        "Wall of Corpses",
        "{1}{B}",
        &["Wall"],
        0,
        2,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::creature().in_combat_with_source().attacking(),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text(
            "{B}, Sacrifice this creature: Destroy target creature this creature is blocking.",
        ),
    )
}
