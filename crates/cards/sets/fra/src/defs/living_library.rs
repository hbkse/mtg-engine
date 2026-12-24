use crate::helpers::*;
use crate::ids::LIVING_LIBRARY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Living Library: {6}, Sacrifice this creature: Choose target creature or planeswalker an opponent controls. Its owner shuffles it into their library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIVING_LIBRARY,
        "Living Library",
        "{2}",
        &["Book", "Illusion"],
        0,
        4,
    )
    .also_type(Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{6}"), Cost::SacrificeThis],
            vec![TargetSpec::creature_or_planeswalker().opponent_controls()],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Shuffled,
            },
        )
        .with_text("{6}, Sacrifice this creature: Choose target creature or planeswalker an opponent controls. Its owner shuffles it into their library."),
    )
}
