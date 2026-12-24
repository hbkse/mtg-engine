use crate::helpers::*;
use crate::ids::AZULA_ALWAYS_LIES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Azula Always Lies: Choose one or both —
// • Target creature gets -1/-1 until end of turn.
// • Put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AZULA_ALWAYS_LIES, "Azula Always Lies", "{1}{B}")
        .with_subtypes(&["Lesson"])
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![TargetSpec::creature()],
                    Effect::Pump {
                        what: Objects::Target(0),
                        power: (-1).into(),
                        toughness: (-1).into(),
                    },
                ),
                (
                    vec![TargetSpec::creature()],
                    plus_one(Objects::Target(0), 1),
                ),
            ],
        )
        .choosing_at_least(1)
}
