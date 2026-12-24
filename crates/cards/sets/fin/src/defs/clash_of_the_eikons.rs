use crate::helpers::*;
use crate::ids::CLASH_OF_THE_EIKONS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Clash of the Eikons: Choose one or more —
// • Target creature you control fights target creature an opponent controls.
// • Remove a lore counter from target Saga you control. (Removing lore counters doesn't cause chapter abilities to trigger.)
// • Put a lore counter on target Saga you control.
pub fn card() -> CardDefinition {
    let saga = || TargetSpec::object(ObjectFilter::permanent().subtype("Saga").you_control());
    CardDefinition::sorcery(CLASH_OF_THE_EIKONS, "Clash of the Eikons", "{G}")
        .modal_choose(
            3,
            false,
            vec![
                (
                    vec![
                        TargetSpec::creature().you_control(),
                        TargetSpec::creature().opponent_controls(),
                    ],
                    Effect::Fight {
                        a: Objects::Target(0),
                        b: Objects::Target(1),
                    },
                ),
                (
                    vec![saga()],
                    Effect::RemoveCounters {
                        from: Objects::Target(0),
                        counter: CounterKind::lore(),
                        count: Amount::Fixed(1),
                    },
                ),
                (
                    vec![saga()],
                    put_counters(Objects::Target(0), CounterKind::lore(), 1),
                ),
            ],
        )
        .choosing_at_least(1)
}
