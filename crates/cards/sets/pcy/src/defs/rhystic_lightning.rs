use crate::helpers::*;
use crate::ids::RHYSTIC_LIGHTNING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Rhystic Lightning: Rhystic Lightning deals 4 damage to any target unless that permanent's controller or that player pays {2}. If they do, Rhystic Lightning deals 2 damage to the permanent or player.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RHYSTIC_LIGHTNING, "Rhystic Lightning", "{2}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::PayOrElse {
            payer: PlayerRef::TargetOrItsController(0),
            cost: ResolutionCost::Mana {
                mana: cost("{2}"),
                life: 0,
            },
            then: Some(Box::new(Effect::damage(2, 0))),
            otherwise: Some(Box::new(Effect::damage(4, 0))),
        },
    )
}
