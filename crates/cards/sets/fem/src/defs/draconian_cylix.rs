use crate::helpers::*;
use crate::ids::DRACONIAN_CYLIX;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Draconian Cylix: {2}, {T}, Discard a card at random: Regenerate target creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DRACONIAN_CYLIX, "Draconian Cylix", "{3}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap, Cost::DiscardAtRandom],
            vec![TargetSpec::creature()],
            Effect::regenerate(Objects::Target(0)),
        )
        .with_text("{2}, {T}, Discard a card at random: Regenerate target creature."),
    )
}
