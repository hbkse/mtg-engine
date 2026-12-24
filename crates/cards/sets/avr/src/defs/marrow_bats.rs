use crate::ids::MARROW_BATS;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Marrow Bats: Flying
// Pay 4 life: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARROW_BATS,
        "Marrow Bats",
        "{4}{B}",
        &["Bat", "Skeleton"],
        4,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::PayLife(4)],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("Pay 4 life: Regenerate this creature."),
    )
}
