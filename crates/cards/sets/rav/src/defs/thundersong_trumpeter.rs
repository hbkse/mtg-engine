use crate::ids::THUNDERSONG_TRUMPETER;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;

// Thundersong Trumpeter: {T}: Target creature can't attack or block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THUNDERSONG_TRUMPETER,
        "Thundersong Trumpeter",
        "{R}{W}",
        &["Human", "Soldier"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantAttackOrBlock),
        )
        .with_text("{T}: Target creature can't attack or block this turn."),
    )
}
