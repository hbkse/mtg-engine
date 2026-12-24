use crate::helpers::*;
use crate::ids::INTO_THIN_AIR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Into Thin Air: Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
// Return target artifact to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INTO_THIN_AIR, "Into Thin Air", "{5}{U}")
        .with_ability(Ability::Affinity(artifact()))
        .spell(
            vec![TargetSpec::object(artifact())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
}
