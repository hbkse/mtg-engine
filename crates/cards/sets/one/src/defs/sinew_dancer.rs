use crate::helpers::*;
use crate::ids::SINEW_DANCER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Sinew Dancer: {3}{W}, {T}: Tap target creature.
// Corrupted — {W}, {T}: Tap target creature. Activate only if an opponent has three or more poison counters.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SINEW_DANCER,
        "Sinew Dancer",
        "{W}",
        &["Phyrexian", "Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{W}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{3}{W}, {T}: Tap target creature."),
    )
    .with_ability(
        activated(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
            false,
            false,
            Some(corrupted()),
        )
        .with_text("Corrupted — {W}, {T}: Tap target creature. Activate only if an opponent has three or more poison counters."),
    )
}
