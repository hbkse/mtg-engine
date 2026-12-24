use crate::ids::PHASE_DOLPHIN;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Phase Dolphin: Whenever this creature attacks, another target attacking creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHASE_DOLPHIN,
        "Phase Dolphin",
        "{2}{U}",
        &["Elemental", "Whale"],
        1,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::creature().attacking().other(),
            )],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
        .with_text("Whenever this creature attacks, another target attacking creature can't be blocked this turn."),
    )
}
