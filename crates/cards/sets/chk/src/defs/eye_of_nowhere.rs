use crate::ids::EYE_OF_NOWHERE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Eye of Nowhere: Return target permanent to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EYE_OF_NOWHERE, "Eye of Nowhere", "{U}{U}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![TargetSpec::permanent()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
}
