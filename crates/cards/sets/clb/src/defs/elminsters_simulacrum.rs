use crate::helpers::*;
use crate::ids::ELMINSTERS_SIMULACRUM;
use mtg_engine_core::ability::CopyExceptions;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Elminster's Simulacrum: For each opponent, you create a token that's a copy of up to one target creature that player controls.
pub fn card() -> CardDefinition {
    // Two players: up to one creature of the one opponent.
    CardDefinition::instant(ELMINSTERS_SIMULACRUM, "Elminster's Simulacrum", "{4}{U}{U}").spell(
        vec![TargetSpec::creature().opponent_controls().optional()],
        token_copy(Objects::EachTarget, CopyExceptions::default()),
    )
}
