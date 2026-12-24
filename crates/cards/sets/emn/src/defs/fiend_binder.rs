use crate::helpers::*;
use crate::ids::FIEND_BINDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Fiend Binder: Whenever this creature attacks, tap target creature defending player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIEND_BINDER,
        "Fiend Binder",
        "{3}{W}",
        &["Human", "Soldier"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text(
            "Whenever this creature attacks, tap target creature defending player controls.",
        ),
    )
}
