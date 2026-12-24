use crate::helpers::*;
use crate::ids::LAMBHOLT_HARRIER;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Lambholt Harrier: {3}{R}: Target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAMBHOLT_HARRIER,
        "Lambholt Harrier",
        "{1}{R}",
        &["Wolf"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{R}")],
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("{3}{R}: Target creature can't block this turn."),
    )
}
