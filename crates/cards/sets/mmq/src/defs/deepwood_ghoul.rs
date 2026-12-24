use crate::ids::DEEPWOOD_GHOUL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Deepwood Ghoul: Pay 2 life: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEEPWOOD_GHOUL,
        "Deepwood Ghoul",
        "{2}{B}",
        &["Zombie"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::PayLife(2)],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("Pay 2 life: Regenerate this creature."),
    )
}
