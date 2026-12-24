use crate::helpers::*;
use crate::ids::SENTRY_OF_THE_UNDERWORLD;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Sentry of the Underworld: Flying, vigilance
// {W}{B}, Pay 3 life: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SENTRY_OF_THE_UNDERWORLD,
        "Sentry of the Underworld",
        "{3}{W}{B}",
        &["Griffin", "Skeleton"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::activated(
            vec![mana("{W}{B}"), Cost::PayLife(3)],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{W}{B}, Pay 3 life: Regenerate this creature."),
    )
}
