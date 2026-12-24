use crate::helpers::*;
use crate::ids::DEVOUT_WITNESS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Devout Witness: {1}{W}, {T}, Discard a card: Destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEVOUT_WITNESS,
        "Devout Witness",
        "{2}{W}",
        &["Human", "Spellshaper"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}"), Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::object(artifact_or_enchantment())],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{1}{W}, {T}, Discard a card: Destroy target artifact or enchantment."),
    )
}
