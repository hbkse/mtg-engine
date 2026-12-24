use crate::helpers::*;
use crate::ids::RAY_OF_DISTORTION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ray of Distortion: Destroy target artifact or enchantment.
// Flashback {4}{W}{W} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(RAY_OF_DISTORTION, "Ray of Distortion", "{3}{W}")
        .spell(
            vec![TargetSpec::object(artifact_or_enchantment())],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_ability(Ability::flashback("{4}{W}{W}"))
}
