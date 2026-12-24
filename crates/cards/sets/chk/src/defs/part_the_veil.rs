use crate::helpers::*;
use crate::ids::PART_THE_VEIL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Part the Veil: Return all creatures you control to their owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PART_THE_VEIL, "Part the Veil", "{3}{U}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![],
            Effect::ReturnToHand(Objects::Matching(creatures_you_control())),
        )
}
