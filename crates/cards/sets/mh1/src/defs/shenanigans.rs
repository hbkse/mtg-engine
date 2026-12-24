use crate::helpers::*;
use crate::ids::SHENANIGANS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Shenanigans: Destroy target artifact.
// Dredge 1 (If you would draw a card, you may mill a card instead. If you do, return this card from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SHENANIGANS, "Shenanigans", "{1}{R}")
        .spell(
            vec![TargetSpec::object(artifact())],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_ability(Ability::dredge(1))
}
