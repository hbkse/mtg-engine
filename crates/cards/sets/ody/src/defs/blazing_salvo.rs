use crate::helpers::*;
use crate::ids::BLAZING_SALVO;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Blazing Salvo: Blazing Salvo deals 3 damage to target creature unless that creature's controller has Blazing Salvo deal 5 damage to them.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLAZING_SALVO, "Blazing Salvo", "{R}").spell(
        vec![TargetSpec::creature()],
        unless_damaged(PlayerRef::ControllerOfTarget(0), 5, Effect::damage(3, 0)),
    )
}
