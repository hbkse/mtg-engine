use crate::ids::TEMPORAL_FISSURE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Temporal Fissure: Return target permanent to its owner's hand.
// Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose new targets for the copies.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TEMPORAL_FISSURE, "Temporal Fissure", "{4}{U}")
        .spell(
            vec![TargetSpec::permanent()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_ability(Ability::storm())
}
