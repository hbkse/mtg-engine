use crate::ids::FATE_TRANSFER;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Fate Transfer: Move all counters from target creature onto another target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FATE_TRANSFER, "Fate Transfer", "{1}{U/B}").spell(
        vec![
            TargetSpec::creature(),
            TargetSpec::object(ObjectFilter::creature().other_than_target(0)),
        ],
        // Rule 122.5: if either target is illegal, nothing moves.
        Effect::MoveAllCounters {
            from: Objects::Target(0),
            to: Objects::Target(1),
        },
    )
}
