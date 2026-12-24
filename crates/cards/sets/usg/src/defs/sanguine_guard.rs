use crate::helpers::*;
use crate::ids::SANGUINE_GUARD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Sanguine Guard: First strike
// {1}{B}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANGUINE_GUARD,
        "Sanguine Guard",
        "{1}{B}{B}",
        &["Phyrexian", "Zombie", "Knight"],
        2,
        2,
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
