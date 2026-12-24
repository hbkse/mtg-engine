use crate::helpers::*;
use crate::ids::SUBTLE_STRIKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Subtle Strike: Choose one or both —
// • Target creature gets -1/-1 until end of turn.
// • Put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUBTLE_STRIKE, "Subtle Strike", "{1}{B}")
        .modal_choose(
            2,
            false,
            vec![
                (vec![TargetSpec::creature()], Effect::pump(0, -1, -1)),
                (
                    vec![TargetSpec::creature()],
                    put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 1),
                ),
            ],
        )
        .choosing_at_least(1)
}
