use crate::helpers::*;
use crate::ids::LIM_DULS_HIGH_GUARD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Lim-Dûl's High Guard: First strike
// {1}{B}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIM_DULS_HIGH_GUARD,
        "Lim-Dûl's High Guard",
        "{1}{B}{B}",
        &["Skeleton"],
        2,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{1}{B}: Regenerate this creature."),
    )
}
