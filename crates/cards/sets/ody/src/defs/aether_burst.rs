use crate::helpers::*;
use crate::ids::AETHER_BURST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Aether Burst: Return up to X target creatures to their owners' hands, where X is one plus the number of cards named Aether Burst in all graveyards as you cast this spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AETHER_BURST, "Aether Burst", "{1}{U}")
        // Rule 601.2c: X is counted as the targets are chosen.
        .spell(
            vec![TargetSpec::creature().up_to(Amount::Plus(
                Box::new(named_in_graveyards("Aether Burst")),
                1,
            ))],
            Effect::ReturnToHand(Objects::EachTarget),
        )
}
