use crate::helpers::*;
use crate::ids::RUSHWOOD_HERBALIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Rushwood Herbalist: {G}, {T}, Discard a card: Regenerate target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUSHWOOD_HERBALIST,
        "Rushwood Herbalist",
        "{2}{G}",
        &["Human", "Spellshaper"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}"), Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::creature()],
            Effect::regenerate(Objects::Target(0)),
        )
        .with_text("{G}, {T}, Discard a card: Regenerate target creature."),
    )
}
