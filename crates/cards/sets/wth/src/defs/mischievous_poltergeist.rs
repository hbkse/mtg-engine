use crate::ids::MISCHIEVOUS_POLTERGEIST;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Mischievous Poltergeist: Flying
// Pay 1 life: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISCHIEVOUS_POLTERGEIST,
        "Mischievous Poltergeist",
        "{2}{B}",
        &["Spirit"],
        1,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::PayLife(1)],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("Pay 1 life: Regenerate this creature."),
    )
}
