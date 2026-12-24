use crate::helpers::*;
use crate::ids::TRAP_RUNNER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Trap Runner: {T}: Target unblocked attacking creature becomes blocked. Activate only during combat after blockers are declared. (This ability works on creatures that can't be blocked.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(TRAP_RUNNER, "Trap Runner", "{2}{W}{W}", &["Human", "Soldier"], 2, 3).with_ability(
        activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().attacking().unblocked())],
            // Rule 509.1h.
            Effect::BecomeBlocked(Objects::Target(0)),
            false,
            false,
            Some(Condition::DuringCombatAfterBlockers),
        )
        .with_text("{T}: Target unblocked attacking creature becomes blocked. Activate only during combat after blockers are declared. (This ability works on creatures that can't be blocked.)"),
    )
}
