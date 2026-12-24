use crate::ids::GROTAG_THRASHER;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::*;

// Grotag Thrasher: Whenever this creature attacks, target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GROTAG_THRASHER,
        "Grotag Thrasher",
        "{4}{R}",
        &["Lizard"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("Whenever this creature attacks, target creature can't block this turn."),
    )
}
